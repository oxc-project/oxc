use oxc_ast::{
    AstKind,
    ast::{BindingPattern, CallExpression, Expression, IdentifierReference},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_str::JSStr;

use crate::{context::LintContext, frameworks::FrameworkOptions, rule::Rule};

fn one_component_per_file_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("There is more than one component in this file.")
        .with_help("Move each component into its own file.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct OneComponentPerFile;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforce that each Vue component is defined in its own file.
    ///
    /// ### Why is this bad?
    ///
    /// Defining multiple Vue components in a single file makes components harder
    /// to locate, reuse, and maintain. Keeping one component per file follows
    /// the Vue style guide and keeps component boundaries clear.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// Vue.component('TodoList', {
    ///   // ...
    /// });
    ///
    /// Vue.component('TodoItem', {
    ///   // ...
    /// });
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// Vue.component('TodoList', {
    ///   // ...
    /// });
    /// ```
    ///
    /// ```vue
    /// <script>
    /// export default {
    ///   // ...
    /// };
    /// </script>
    /// ```
    OneComponentPerFile,
    vue,
    style,
    recommended,
    version = "next",
    short_description = "Enforce that each component should be in its own file.",
);

impl Rule for OneComponentPerFile {
    fn run_once(&self, ctx: &LintContext) {
        let is_vue_non_setup = ctx.file_extension().is_some_and(|ext| ext == "vue")
            && ctx.frameworks_options() != FrameworkOptions::VueSetup;

        let mut components: Vec<Span> = Vec::new();

        for node in ctx.nodes() {
            match node.kind() {
                AstKind::ExportDefaultDeclaration(export_default) if is_vue_non_setup => {
                    if let Some(expr) = export_default.declaration.as_expression()
                        && let Expression::ObjectExpression(obj) = expr.get_inner_expression()
                    {
                        components.push(obj.span);
                    }
                }
                AstKind::CallExpression(call_expr) => {
                    if let Some(span) = vue_component_definition_span(call_expr, ctx) {
                        components.push(span);
                    }
                }
                _ => {}
            }
        }

        if components.len() > 1 {
            for span in components {
                ctx.diagnostic(one_component_per_file_diagnostic(span));
            }
        }
    }
}

fn vue_component_definition_span(
    call_expr: &CallExpression<'_>,
    ctx: &LintContext<'_>,
) -> Option<Span> {
    let last_arg = call_expr.arguments.last()?.as_expression()?.get_inner_expression();
    let Expression::ObjectExpression(obj) = last_arg else {
        return None;
    };

    let callee = call_expr.callee.get_inner_expression();

    if let Some(member_expr) = callee.as_member_expression() {
        let Expression::Identifier(obj_ident) = member_expr.object().get_inner_expression() else {
            return None;
        };
        let prop_name = member_expr.static_property_name().and_then(JSStr::as_str)?;

        let is_component = if obj_ident.name == "Vue" {
            matches!(prop_name, "component" | "extend")
        } else {
            prop_name == "component"
        };

        return is_component.then_some(obj.span);
    }

    let Expression::Identifier(ident) = callee else {
        return None;
    };

    match ident.name.as_str() {
        "defineNuxtComponent" => Some(obj.span),
        "component" | "createApp" | "defineComponent"
            if is_global_or_imported_from_vue(ident, ctx) =>
        {
            Some(obj.span)
        }
        _ => None,
    }
}

fn is_vue_package_name(source: &str) -> bool {
    matches!(source, "vue" | "@vue/composition-api" | "@nuxtjs/composition-api")
}

fn is_global_or_imported_from_vue(ident: &IdentifierReference<'_>, ctx: &LintContext<'_>) -> bool {
    let Some(symbol_id) = ctx.scoping().get_reference(ident.reference_id()).symbol_id() else {
        return true;
    };

    let decl_id = ctx.scoping().symbol_declaration(symbol_id);
    let decl_node = ctx.nodes().get_node(decl_id);

    match decl_node.kind() {
        AstKind::ImportSpecifier(_)
        | AstKind::ImportDefaultSpecifier(_)
        | AstKind::ImportNamespaceSpecifier(_) => {
            if let AstKind::ImportDeclaration(import_decl) = ctx.nodes().parent_kind(decl_id) {
                return import_decl.source.value.as_str().is_some_and(is_vue_package_name);
            }
            true
        }
        AstKind::VariableDeclarator(var_decl) => {
            if matches!(var_decl.id, BindingPattern::ObjectPattern(_))
                && let Some(init) = &var_decl.init
                && let Expression::CallExpression(req_call) = init.get_inner_expression()
                && req_call.callee.is_specific_id("require")
            {
                let source =
                    req_call.arguments.first().and_then(|arg| arg.as_expression()).and_then(
                        |expr| match expr.get_inner_expression() {
                            Expression::StringLiteral(lit) => lit.value.as_str(),
                            _ => None,
                        },
                    );
                return source.is_some_and(is_vue_package_name);
            }
            true
        }
        AstKind::Function(_) | AstKind::Class(_) | AstKind::CatchParameter(_) => false,
        _ => true,
    }
}

#[test]
fn test() {
    use std::path::PathBuf;

    use crate::tester::Tester;

    let pass = vec![
        ("Vue.component('name', {})", None, None, Some(PathBuf::from("test.js"))),
        (
            "
                    Vue.component('name', {})
                    new Vue({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    const foo = {}
                    new Vue({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        ("<script>export default {}</script>", None, None, Some(PathBuf::from("test.vue"))),
        (
            "<script>
                  export default {
                    components: {
                      test: {
                        name: 'foo'
                      }
                    }
                  }
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                    Vue.mixin({})
                    Vue.component('name', {})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    import { createApp } from 'vue'
                    createApp({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    import { component } from 'other.js'
                    component({})
                    component({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    import { createApp } from 'other.js'
                    createApp({})
                    createApp({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    import { defineComponent } from 'other.js'
                    defineComponent({})
                    defineComponent({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    function createApp() {}
                    createApp({})
                    createApp({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    const { createApp } = require('other.js')
                    createApp({})
                    createApp({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    app.mixin({})
                    app.component('name', {})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "<script>
                    import { defineComponent } from 'vue'
                    export default defineComponent({})
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
    ];

    let fail = vec![
        (
            "
                    Vue.component('name', {})
                    Vue.component('name', {})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    Vue.component('TodoList', {
                      // ...
                    })
            
                    Vue.component('TodoItem', {
                      // ...
                    })
                    export default {}
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "<script>
                    Vue.component('name', {})
                    export default {}
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "<script>
                    import { component } from 'vue'
                    component('', {})
                    component('', {})
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "<script>
                    const { component } = Vue
                    component('', {})
                    component('', {})
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "<script>
                    import { component } from '@vue/composition-api'
                    component('', {})
                    component('', {})
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "<script>
                    import { createApp } from 'vue'
                    createApp({})
                    createApp({})
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "<script>
                    import { createApp } from '@vue/composition-api'
                    createApp({})
                    createApp({})
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                    const { createApp } = Vue
                    createApp({})
                    createApp({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    const createApp = Vue.createApp
                    createApp({})
                    createApp({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "<script>
                    import { defineComponent } from 'vue'
                    defineComponent({})
                    defineComponent({})
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "<script>
                    import { defineComponent } from '@vue/composition-api'
                    defineComponent('', {})
                    defineComponent('', {})
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "<script>
                    defineComponent({})
                    defineComponent({})
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "<script>
                    const { defineComponent } = require('vue')
                    defineComponent({})
                    defineComponent({})
                  </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
        (
            "
                    app.component('a', {})
                    app.component('b', {})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    Vue.extend({})
                    Vue.extend({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
        (
            "
                    defineNuxtComponent({})
                    defineNuxtComponent({})
                  ",
            None,
            None,
            Some(PathBuf::from("test.js")),
        ),
    ];

    Tester::new(OneComponentPerFile::NAME, OneComponentPerFile::PLUGIN, pass, fail)
        .test_and_snapshot();
}
