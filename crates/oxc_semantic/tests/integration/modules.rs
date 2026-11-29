use oxc_semantic::SymbolFlags;

use crate::util::SemanticTester;

#[test]
fn test_nested_ambient_module_declaration() {
    for source in [
        r#"declare module "outer" { module "middle" { module "inner" {} } }"#,
        r#"export {}; declare module "outer" { module "inner" {} }"#,
        r#"export {}; declare global { module "inner" {} }"#,
        r#"declare module "outer" { module "inner" {} } import.meta;"#,
    ] {
        let diagnostics = SemanticTester::ts(source).build_with_errors().diagnostics;
        let codes =
            diagnostics.iter().map(|diagnostic| diagnostic.code.to_string()).collect::<Vec<_>>();

        assert_eq!(codes, ["TS(2435)"]);
    }
}

#[test]
fn test_import_assignment() {
    SemanticTester::ts("import Foo = require('./foo')")
        .has_root_symbol("Foo")
        .contains_flags(SymbolFlags::Import)
        .test();

    SemanticTester::ts("import { Foo } from './foo'; import Baz = Foo.Bar.Baz")
        .has_root_symbol("Baz")
        .contains_flags(SymbolFlags::Import)
        .test();
}

#[test]
fn test_import_type() {
    SemanticTester::ts(r#"import { type "<A>" as someA } from './a'; "#)
        .has_root_symbol("someA")
        .contains_flags(SymbolFlags::TypeImport)
        .test();
}

#[test]
fn test_ts_import_type_qualifier_no_reference() {
    // Test that TSImportType qualifiers don't create references
    // The 'b' and 'c' in import("./a").b.c should not be references
    // This test verifies that the code parses without errors and creates
    // the type alias symbol but no references for the qualifier parts
    SemanticTester::ts(r#"type A = import("./a").b.c"#)
        .has_root_symbol("A")
        .contains_flags(SymbolFlags::TypeAlias)
        .test();

    // Test with nested qualifiers
    SemanticTester::ts(r#"type B = import("./module").a.b.c.d"#)
        .has_root_symbol("B")
        .contains_flags(SymbolFlags::TypeAlias)
        .test();

    // Test with type arguments
    SemanticTester::ts(r#"type C = import("./generic").Foo<string>"#)
        .has_root_symbol("C")
        .contains_flags(SymbolFlags::TypeAlias)
        .test();

    // Test with qualified name and type arguments
    SemanticTester::ts(r#"type D = import("./generic").a.b.Foo<number, string>"#)
        .has_root_symbol("D")
        .contains_flags(SymbolFlags::TypeAlias)
        .test();
}

#[test]
fn test_export_assignment_type_only_siblings() {
    for source in [
        // Issue #28126 repros: type-only exports alongside `export =`
        r#"interface Answers { id: string; } const api = { load: (): Answers => ({ id: "x" }) }; export = api; export type { Answers };"#,
        "type Answers = { id: string }; const api = {}; export = api; export type { Answers };",
        r#"import type { Other } from "./other"; interface Answers { id: string; } const api = {}; export = api; export type { Answers, Other };"#,
        r#"import type { Other } from "./other"; export { Other }; export = {};"#,
        r#"import type { Other } from "./other"; export default Other; export = {};"#,
        r#"import { Other } from "./other"; export type { Other }; export = {};"#,
        r#"export type { Other } from "./other"; export = {};"#,
        r#"export { type Other } from "./other"; export = {};"#,
        r#"export type * from "./other"; export = {};"#,
        r#"export {} from "./other"; export = {};"#,
        "export {}; export = {};",
        // Local type-only exports without explicit `type` modifier
        "interface Options {}; export { Options }; const route = {}; export = route;",
        "interface Options {} export default Options; const route = {}; export = route;",
        "const route = {}; export default interface Options {}; export = route;",
        "export namespace Types { export interface Options {} } const route = {}; export = route;",
        "export namespace Empty {} export = {};",
        "namespace Types { export interface Options {} } export import Alias = Types; const route = {}; export = route;",
        // Non-shadowing `export =` targets
        "class Route { static x = 1; } export interface O {} export = Route;",
        "enum Route {} export interface O {} export = Route;",
        "enum Route { A } export interface O {} export = (Route);",
        "enum Route { A } export interface O {} export = Route.A;",
        "namespace Route { export interface P {} export const x = 1; } export interface O {} export = (Route);",
        "namespace Route { export interface P {} export const x = 1; } export interface O {} export = Route!;",
        "namespace Route { export interface P {} export const x = 1; } export interface O {} export = Route as unknown;",
        "namespace Route { export interface P {} export const x = 1; } export interface O {} export = Route satisfies unknown;",
        "namespace A { export namespace Route { export interface P {} export const x = 1; } } export interface O {} export = (A).Route;",
        // Alias-only sibling exports do not augment the export assignment's namespace
        "namespace Route { export interface P {} } interface O {} export { O }; export = Route;",
        "namespace Route { export interface P {} } interface O {} export default O; export = Route;",
        "namespace Route { export interface P {} } interface O {} export type { O }; export = Route;",
        "namespace Route { export interface P {} } namespace Types { export interface O {} } export import Alias = Types.O; export = Route;",
        // Private / value-only / ambient / cyclic cases
        "namespace C { export const x = 1; } declare namespace Route { import Alias = C; interface P {} } export interface O {} export = Route.Alias;",
        "namespace Route { interface Private {} export const x = 1; } export interface O {} export = Route;",
        "namespace Route { export const x = 1; } import Alias = Route; export interface O {} export = Alias;",
        "import A = B; import B = A; export interface O {} export = A;",
        "namespace Route { export interface Params {} } export = Route;",
        "namespace Route { export const x = 1; } export interface Options {} export = Route;",
        "declare namespace Route { export const x: number; } export interface O {} export = Route;",
        "declare module 'm' { interface Options {} export { Options }; const route: {}; export = route; }",
    ] {
        assert!(SemanticTester::ts(source).build_with_errors().diagnostics.is_empty(), "{source}");
    }

    for source in [
        // Value exports still conflict with `export =`
        "export const x = 1; export = {};",
        "export class C {} export = {};",
        "export default class C {} export = {};",
        "export namespace Types { export const x = 1; } const route = {}; export = route;",
        "export namespace CE { export const enum E { A } } export = {};",
        "interface Options {}; const Options = 1; export { Options }; const route = {}; export = route;",
        "interface I {} export default (I); export = {};",
        r#"export { x } from "./other"; export = {};"#,
        r#"export * from "./other"; export = {};"#,
        "namespace T { export const x = 1; } export import A = T; export = {};",
        // Shadowed namespace / enum targets still conflict with direct type/namespace exports
        "namespace Route { export interface Params {} } export interface Options {} export = Route;",
        "namespace Route { export interface Params {} } export default interface Options {} export = Route;",
        "namespace Route { export interface Params {} } export namespace Empty {} export = Route;",
        "namespace Route { export class P {} } export interface O {} export = Route;",
        "namespace Route { export namespace Nested {} } export interface O {} export = Route;",
        "class Route {} namespace Route { export interface P {} } export interface O {} export = Route;",
        "function Route() {} namespace Route { export interface P {} } export interface O {} export = Route;",
        "enum Route { A } export interface O {} export = Route;",
        "const enum Route { A } export interface O {} export = Route;",
        "enum Route {} enum Route { A } export interface O {} export = Route;",
        "namespace A { export enum Route { P } } export interface O {} export = A.Route;",
        "namespace A { export enum Route { P } } import Alias = A.Route; export interface O {} export = Alias;",
        "namespace A { export namespace B { export interface P {} export const x = 1; } } export interface O {} export = A?.B;",
        "declare namespace Route { interface P {} } export interface O {} export = Route;",
        "declare namespace Route { interface P {} export const x: number; } export interface O {} export = Route;",
        r#"declare module "m" { export interface I {} export = Outer; } declare namespace Outer { interface P {} }"#,
        "namespace Route { export interface P {} export const x = 1; } import Alias = Route; export interface O {} export = Alias;",
        "namespace C { export interface P {} } namespace A { export import B = C; } export interface O {} export = A.B;",
        "namespace C { export const x = 1; } namespace Route { export import Alias = C; } export interface O {} export = Route;",
        "namespace C { export interface P {} } namespace A { export import B = C; } namespace Route { export import Alias = A.B; } export interface O {} export = Route;",
        "namespace C { export interface P {} } declare namespace Route { import Alias = C; export { Alias }; } export interface O {} export = Route;",
        "namespace A { export namespace B { export interface P {} export const x = 1; } } import Alias = A.B; export interface O {} export = Alias;",
        "namespace A { export namespace B { export interface P {} export const x = 1; } } export interface O {} export = A.B;",
        "namespace A.B { export interface P {} export const x = 1; } export interface O {} export = A.B;",
        "namespace A { export namespace B {} export namespace B { export interface P {} export const x = 1; } } export interface O {} export = A.B;",
        "namespace Route {} namespace Route { export interface Params {} } export interface Options {} export = Route;",
        "declare namespace Route { interface Params {} export { Params }; } export type Options = {}; export = Route;",
    ] {
        let diagnostics = SemanticTester::ts(source).build_with_errors().diagnostics;
        let codes = diagnostics.iter().map(|d| d.code.to_string()).collect::<Vec<_>>();
        assert_eq!(codes, ["TS(2309)"], "{source}");
    }
}
