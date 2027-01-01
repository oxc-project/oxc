use std::path::Path;

use oxc_allocator::Allocator;
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_diagnostics::Diagnostics;
use oxc_parser::Source;
use oxc_semantic::SemanticBuilder;
use oxc_span::SourceType;
use oxc_transformer::{
    ClassPropertiesOptions, ESTarget, HelperLoaderMode, TransformOptions, Transformer,
};

fn codegen(source_text: &str, source_type: SourceType) -> String {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, source_type, &allocator).parse();
    assert!(ret.diagnostics.is_empty());
    Codegen::new()
        .with_options(CodegenOptions { single_quote: true, ..CodegenOptions::default() })
        .build(&ret.program)
        .code
}

fn transform_ts(source_text: &str, options: &TransformOptions) -> Result<String, Diagnostics> {
    let allocator = Allocator::default();
    let ret = Source::from_str(source_text, SourceType::ts(), &allocator).parse();
    assert!(ret.diagnostics.is_empty(), "{:?}", ret.diagnostics);
    let mut program = ret.program;
    let scoping = SemanticBuilder::new().build(&program).semantic.into_scoping();
    let ret = Transformer::new(&allocator, Path::new(""), options)
        .build_with_scoping(scoping, &mut program);
    if !ret.diagnostics.is_empty() {
        return Err(ret.diagnostics);
    }
    let code = Codegen::new()
        .with_options(CodegenOptions { single_quote: true, ..CodegenOptions::default() })
        .build(&program)
        .code;
    Ok(code)
}

fn external_options(target: ESTarget) -> TransformOptions {
    let mut options = TransformOptions::from(target);
    options.helper_loader.mode = HelperLoaderMode::External;
    options
}

#[test]
fn lowered_define_semantics_uses_define_property() {
    let options = external_options(ESTarget::ES2021);
    let source = r"
class UserEvent extends Event {
  constructor(public type: string) {
    super(type);
  }
}
";
    let expected = r#"
class UserEvent extends Event {
  constructor(type) {
    super(type);
    babelHelpers.defineProperty(this, "type", type);
  }
}
"#;
    assert_eq!(transform_ts(source, &options), Ok(codegen(expected, SourceType::mjs())));
}

#[test]
fn lowered_define_semantics_runtime_helper_import() {
    let options = TransformOptions::from(ESTarget::ES2021);
    let source = r"
export class UserEvent extends Event {
  constructor(public type: string) {
    super(type);
  }
}
";
    let output = transform_ts(source, &options).unwrap();
    assert!(
        output.contains("@oxc-project/runtime/helpers/defineProperty"),
        "expected runtime defineProperty import:\n{output}"
    );
    assert!(
        output.contains("_defineProperty(this, 'type', type)"),
        "expected _defineProperty call:\n{output}"
    );
}

#[test]
fn lowered_define_semantics_clash_renaming_and_field_order() {
    let options = external_options(ESTarget::ES2021);
    let source = r"
let x = 10;
class Foo {
  field = x;
  constructor(public x: number) {}
}
";
    let expected = r#"
let x = 10;
class Foo {
  constructor(_x) {
    babelHelpers.defineProperty(this, "x", _x);
    babelHelpers.defineProperty(this, "field", x);
  }
}
"#;
    assert_eq!(transform_ts(source, &options), Ok(codegen(expected, SourceType::mjs())));
}

#[test]
fn standard_decorator_es2022_declares_before_fields_and_assigns_after() {
    let options = external_options(ESTarget::ES2022);
    let source = r"
function trace(_value: unknown, _context: ClassDecoratorContext) {}

@trace
class User {
  greeting = this.greet();
  constructor(public name: string) {}
  greet() {
    return `hi ${this.name}`;
  }
}
";
    let output = transform_ts(source, &options).unwrap();
    let define_name = output
        .find("babelHelpers.defineProperty(this, 'name', void 0)")
        .unwrap_or_else(|| panic!("expected name field declaration:\n{output}"));
    let define_greeting = output
        .find("babelHelpers.defineProperty(this, 'greeting', this.greet())")
        .unwrap_or_else(|| panic!("expected greeting field init:\n{output}"));
    let assign_name = output
        .find("this.name = name;")
        .unwrap_or_else(|| panic!("expected name assignment:\n{output}"));
    assert!(
        define_name < define_greeting && define_greeting < assign_name,
        "expected declare -> other fields -> assign order:\n{output}"
    );

    // Control case: undecorated class at ES2022 keeps native fields.
    let plain = r"
class User {
  greeting = this.greet();
  constructor(public name: string) {}
  greet() {
    return `hi ${this.name}`;
  }
}
";
    let plain_expected = r"
class User {
  name;
  greeting = this.greet();
  constructor(name) {
    this.name = name;
  }
  greet() {
    return `hi ${this.name}`;
  }
}
";
    assert_eq!(transform_ts(plain, &options), Ok(codegen(plain_expected, SourceType::mjs())));
}

#[test]
fn private_methods_install_before_parameter_property() {
    let source = r"
class User extends Model {
  other = 1;
  constructor(public override id: number) {
    super();
  }
  override changed() {
    this.#save();
  }
  #save() {}
}
";

    // Assignment semantics (`useDefineForClassFields: false`)
    let mut set_options = external_options(ESTarget::ES2021);
    set_options.assumptions.set_public_class_fields = true;
    set_options.typescript.remove_class_fields_without_initializer = true;
    let set_output = transform_ts(source, &set_options).unwrap();
    let brand =
        set_output.find("babelHelpers.classPrivateMethodInitSpec(this, _User_brand)").unwrap();
    let param = set_output.find("this.id = id;").unwrap();
    let other = set_output.find("this.other = 1;").unwrap();
    assert!(
        brand < param && param < other,
        "expected brand -> param -> other field:\n{set_output}"
    );

    // Define semantics (`useDefineForClassFields: true`) at ES2021
    let define_options = external_options(ESTarget::ES2021);
    let define_output = transform_ts(source, &define_options).unwrap();
    let brand =
        define_output.find("babelHelpers.classPrivateMethodInitSpec(this, _User_brand)").unwrap();
    let param = define_output.find("babelHelpers.defineProperty(this, 'id', id)").unwrap();
    let other = define_output.find("babelHelpers.defineProperty(this, 'other', 1)").unwrap();
    assert!(
        brand < param && param < other,
        "expected brand -> define param -> define other field:\n{define_output}"
    );

    // `class_properties.loose: true` without `assumptions.set_public_class_fields`
    let mut loose_options = external_options(ESTarget::ES2021);
    loose_options.env.es2022.class_properties.as_mut().unwrap().loose = true;
    let loose_output = transform_ts(source, &loose_options).unwrap();
    let brand =
        loose_output.find("babelHelpers.classPrivateMethodInitSpec(this, _User_brand)").unwrap();
    let param = loose_output.find("this.id = id;").unwrap();
    let other = loose_output.find("this.other = 1;").unwrap();
    assert!(
        brand < param && param < other,
        "expected brand -> param -> other field in loose mode:\n{loose_output}"
    );
}

#[test]
fn add_initializer_runs_before_parameter_property() {
    let source = r"
class Service {
  other = 1;
  constructor(public id: number) {}
  @observeId refresh() {}
}
";

    // Assignment semantics (`useDefineForClassFields: false`) at ES2022
    let mut set_options = external_options(ESTarget::ES2022);
    set_options.assumptions.set_public_class_fields = true;
    set_options.typescript.remove_class_fields_without_initializer = true;
    let set_output = transform_ts(source, &set_options).unwrap();
    let init = set_output.find("babelHelpers.runInitializers(_init, 5, this)").unwrap();
    let param = set_output.find("this.id = id;").unwrap();
    let other = set_output.find("this.other = 1;").unwrap();
    assert!(
        init < param && param < other,
        "expected addInitializer -> param -> other field:\n{set_output}"
    );

    // Define semantics (`useDefineForClassFields: true`) at ES2022
    let define_options = external_options(ESTarget::ES2022);
    let define_output = transform_ts(source, &define_options).unwrap();
    let init = define_output.find("babelHelpers.runInitializers(_init, 5, this)").unwrap();
    let declare_id = define_output.find("babelHelpers.defineProperty(this, 'id', void 0)").unwrap();
    let other = define_output.find("babelHelpers.defineProperty(this, 'other', 1)").unwrap();
    let assign_id = define_output.find("this.id = id;").unwrap();
    assert!(
        init < declare_id && declare_id < other && other < assign_id,
        "expected addInitializer -> declare param -> other field -> assign param:\n{define_output}"
    );

    // Define semantics at ES2021 with standard decorators
    let es2021_options = external_options(ESTarget::ES2021);
    let es2021_output = transform_ts(source, &es2021_options).unwrap();
    let init = es2021_output.find("babelHelpers.runInitializers(_init, 5, this)").unwrap();
    let define_id = es2021_output.find("babelHelpers.defineProperty(this, 'id', id)").unwrap();
    let other = es2021_output.find("babelHelpers.defineProperty(this, 'other', 1)").unwrap();
    assert!(
        init < define_id && define_id < other,
        "expected addInitializer -> define param -> other field at ES2021:\n{es2021_output}"
    );
}

#[test]
fn lowered_parameter_properties_edge_cases() {
    // Nested classes + constructor overloads + private method + addInitializer + removed field
    let source = r"
@dec
class Outer {
  p: number;
  field = 1;
  constructor(p: number);
  constructor(public p: number) {
    class Inner {
      innerField = 2;
      constructor(public q: number) {}
      #priv() {}
    }
  }
  @methodDec m() {}
  #outerPriv() {}
}
";
    let options = external_options(ESTarget::ES2022);
    let output = transform_ts(source, &options).unwrap();
    let outer_brand =
        output.find("babelHelpers.classPrivateMethodInitSpec(this, _Outer_brand)").unwrap();
    let outer_init = output.find("babelHelpers.runInitializers(_init, 5, this)").unwrap();
    let outer_decl = output.find("babelHelpers.defineProperty(this, 'p', void 0)").unwrap();
    let outer_field = output.find("babelHelpers.defineProperty(this, 'field', 1)").unwrap();
    let outer_assign = output.find("this.p = p;").unwrap();
    assert!(
        outer_brand < outer_init
            && outer_init < outer_decl
            && outer_decl < outer_field
            && outer_field < outer_assign,
        "expected brand -> addInitializer -> declare -> field -> assign:\n{output}"
    );
    // Inner class is undecorated at ES2022 so it keeps native fields
    assert!(output.contains("q;\n"), "expected inner native parameter property field:\n{output}");

    // Same source at ES2021 lowers both Outer and Inner
    let es2021_options = external_options(ESTarget::ES2021);
    let es2021_output = transform_ts(source, &es2021_options).unwrap();
    let inner_brand =
        es2021_output.find("babelHelpers.classPrivateMethodInitSpec(this, _Inner_brand)").unwrap();
    let inner_param = es2021_output.find("babelHelpers.defineProperty(this, 'q', q)").unwrap();
    let inner_field =
        es2021_output.find("babelHelpers.defineProperty(this, 'innerField', 2)").unwrap();
    assert!(
        inner_brand < inner_param && inner_param < inner_field,
        "expected inner brand -> define param -> define field:\n{es2021_output}"
    );

    // Nested classes inside static field, instance field, and constructor body, plus constructor
    // overloads, abstract class, and declare class (all verified by the debug_assert in
    // `ClassProperties::exit_program` that `lowered_constructor_inits` is empty on exit).
    let lifetime_cases = r"
declare class Ambient {
  a: number;
  constructor(public x: number);
}
abstract class AbstractBase {
  static nested = class StaticNested {
    s = 1;
    constructor(public sn: number) {}
  };
  inst = class InstanceNested {
    i = 2;
    constructor(public instParam: number) {}
  };
  abstract m(): void;
  constructor(x: number);
  constructor(public x: number) {}
}
";
    let lifetime_output = transform_ts(lifetime_cases, &es2021_options).unwrap();
    assert!(
        !lifetime_output.contains("Ambient"),
        "declare class should be erased:\n{lifetime_output}"
    );
    let sn_param = lifetime_output.find("babelHelpers.defineProperty(this, 'sn', sn)").unwrap();
    let sn_field = lifetime_output.find("babelHelpers.defineProperty(this, 's', 1)").unwrap();
    assert!(sn_param < sn_field, "expected StaticNested param before field:\n{lifetime_output}");
    let inst_param =
        lifetime_output.find("babelHelpers.defineProperty(this, 'instParam', instParam)").unwrap();
    let inst_field = lifetime_output.find("babelHelpers.defineProperty(this, 'i', 2)").unwrap();
    assert!(
        inst_param < inst_field,
        "expected InstanceNested param before field:\n{lifetime_output}"
    );
    let abs_param = lifetime_output.find("babelHelpers.defineProperty(this, 'x', x)").unwrap();
    let abs_field = lifetime_output
        .find("babelHelpers.defineProperty(this, 'inst', class InstanceNested")
        .unwrap();
    assert!(
        abs_param < abs_field,
        "expected AbstractBase param before instance field:\n{lifetime_output}"
    );
}

#[test]
fn conditional_super_inserts_param_props_inside_super_helper() {
    let es2021_options = external_options(ESTarget::ES2021);
    let source = r"
let x = 10;
class Sub extends Base {
  field = x;
  constructor(public x: number, cond: boolean) {
    if (cond) {
      super();
    } else {
      super();
    }
  }
  #priv() {}
}
";

    // ES2021 define semantics: super(..._args) -> brand -> defineProperty(x) -> defineProperty(field) -> this
    let define_output = transform_ts(source, &es2021_options).unwrap();
    let expected_define = r"
let x = 10;
var _Sub_brand = /* @__PURE__ */ new WeakSet();
class Sub extends Base {
  constructor(_x, cond) {
    var _super = (..._args) => (
      super(..._args),
      babelHelpers.classPrivateMethodInitSpec(this, _Sub_brand),
      babelHelpers.defineProperty(this, 'x', _x),
      babelHelpers.defineProperty(this, 'field', x),
      this
    );
    if (cond) {
      _super();
    } else {
      _super();
    }
  }
}
function _priv() {}
";
    assert_eq!(define_output, codegen(expected_define, SourceType::mjs()));

    // ES2021 assignment semantics (`set_public_class_fields`):
    // super(..._args) -> brand -> this.x = _x -> this.field = x -> this
    let mut set_options = external_options(ESTarget::ES2021);
    set_options.assumptions.set_public_class_fields = true;
    let set_output = transform_ts(source, &set_options).unwrap();
    let expected_set = r"
let x = 10;
var _Sub_brand = /* @__PURE__ */ new WeakSet();
class Sub extends Base {
  constructor(_x, cond) {
    var _super = (..._args) => (
      super(..._args),
      babelHelpers.classPrivateMethodInitSpec(this, _Sub_brand),
      this.x = _x,
      this.field = x,
      this
    );
    if (cond) {
      _super();
    } else {
      _super();
    }
  }
}
function _priv() {}
";
    assert_eq!(set_output, codegen(expected_set, SourceType::mjs()));

    // ES2021 assignment semantics (`class_properties.loose: true`)
    let mut loose_options = external_options(ESTarget::ES2021);
    loose_options.env.es2022.class_properties.as_mut().unwrap().loose = true;
    let loose_output = transform_ts(source, &loose_options).unwrap();
    assert!(
        !loose_output.contains("defineProperty"),
        "unexpected defineProperty in loose mode:\n{loose_output}"
    );
    assert!(
        loose_output.contains(
            "babelHelpers.classPrivateMethodInitSpec(this, _Sub_brand), this.x = _x, this.field = x, this"
        ),
        "expected brand -> this.x = _x -> this.field = x inside _super:\n{loose_output}"
    );

    // ES2022 standard decorators (define semantics):
    // super(..._args) -> addInitializer -> declare x -> define field -> assign this.x = x -> this
    let dec_source = r"
@dec
class Sub extends Base {
  a = 1;
  constructor(public x: number, cond: boolean) {
    if (cond) {
      super();
    } else {
      super();
    }
  }
  @methodDec m() {}
}
";
    let es2022_options = external_options(ESTarget::ES2022);
    let dec_output = transform_ts(dec_source, &es2022_options).unwrap();
    let super_args = dec_output.find("super(..._args)").unwrap();
    let init = dec_output.find("babelHelpers.runInitializers(_init, 5, this)").unwrap();
    let decl_x = dec_output.find("babelHelpers.defineProperty(this, 'x', void 0)").unwrap();
    let field_a = dec_output.find("babelHelpers.defineProperty(this, 'a', 1)").unwrap();
    let assign_x = dec_output.find("this.x = x").unwrap();
    let cond_if = dec_output.find("if (cond)").unwrap();
    assert!(
        super_args < init
            && init < decl_x
            && decl_x < field_a
            && field_a < assign_x
            && assign_x < cond_if,
        "expected super -> addInitializer -> declare -> field -> assign inside _super before if:\n{dec_output}"
    );

    // `super()` in constructor params (`SuperFnOutsideClass`): `_super` is emitted outside the
    // constructor scope so parameter property init falls back to the start of the constructor body
    // (which runs after parameter `super()` evaluation).
    let param_super = r"
class Sub extends Base {
  a = 1;
  constructor(public x: number, y = super()) {}
}
";
    let param_super_output = transform_ts(param_super, &es2021_options).unwrap();
    let expected_param_super = r"
let _super = function() {
  'use strict';
  babelHelpers.defineProperty(this, 'a', 1);
  return this;
};
class Sub extends Base {
  constructor(x, y = _super.call(super())) {
    babelHelpers.defineProperty(this, 'x', x);
  }
}
";
    assert_eq!(param_super_output, codegen(expected_param_super, SourceType::mjs()));
}

#[test]
fn standard_decorators_with_class_properties_loose() {
    let class_dec_source = r"
@dec
class Foo {
  other = 1;
  constructor(public x: number) {}
}
";
    // Both ES2021 with `loose: true` and ES2022 with explicit `class_properties: Some({ loose: true })`
    // select `ClassTransform::ClassProperties { loose: true }`, using assignment semantics with no
    // duplicate `defineProperty` declaration.
    for target in [ESTarget::ES2021, ESTarget::ES2022] {
        let mut options = external_options(target);
        options.env.es2022.class_properties = Some(ClassPropertiesOptions { loose: true });
        let output = transform_ts(class_dec_source, &options).unwrap();
        assert!(
            !output.contains("defineProperty"),
            "unexpected defineProperty in loose mode ({target:?}):\n{output}"
        );
        let assign_x = output.find("this.x = x;").unwrap();
        let assign_other = output.find("this.other = 1;").unwrap();
        assert!(
            assign_x < assign_other,
            "expected param property before field in loose mode ({target:?}):\n{output}"
        );
    }

    // Decorated method (`addInitializer`) + field + parameter property under `loose: true`
    let method_dec_source = r"
class Service {
  other = 1;
  constructor(public id: number) {}
  @observeId refresh() {}
}
";
    let mut options = external_options(ESTarget::ES2022);
    options.env.es2022.class_properties = Some(ClassPropertiesOptions { loose: true });
    let output = transform_ts(method_dec_source, &options).unwrap();
    assert!(
        !output.contains("defineProperty"),
        "unexpected defineProperty in loose mode with method decorator:\n{output}"
    );
    let init = output.find("babelHelpers.runInitializers(_init, 5, this)").unwrap();
    let assign_id = output.find("this.id = id;").unwrap();
    let assign_other = output.find("this.other = 1;").unwrap();
    assert!(
        init < assign_id && assign_id < assign_other,
        "expected addInitializer -> param -> field in loose mode:\n{output}"
    );
}
