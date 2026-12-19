use oxc_ast::{
    AstKind,
    ast::{ImportDeclarationSpecifier, ModuleExportName, StringLiteral},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{context::LintContext, rule::Rule};

fn prefer_import_from_vue_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Use imports from `vue` instead of `@vue/*`.").with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferImportFromVue;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforce imports from `vue` instead of `@vue/*`.
    ///
    /// ### Why is this bad?
    ///
    /// Imports from the following modules are almost always wrong. You should import from vue instead.
    /// - `@vue/runtime-dom`
    /// - `@vue/runtime-core`
    /// - `@vue/reactivity`
    /// - `@vue/shared`
    ///
    /// Matching [eslint-plugin-vue], an import or re-export is only reported when `vue` actually
    /// provides at least one of the imported names; names that `vue` does not re-export (e.g.
    /// `escapeHtml` or `isArray` from `@vue/shared`) must keep their original module. The autofix
    /// is only offered when `vue` re-exports every imported name.
    ///
    /// [eslint-plugin-vue]: https://eslint.vuejs.org/rules/prefer-import-from-vue.html
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// import { createApp } from '@vue/runtime-dom'
    /// import { Component } from '@vue/runtime-core'
    /// import { ref } from '@vue/reactivity'
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// import { createApp, ref, Component } from 'vue'
    /// import { escapeHtml } from '@vue/shared' // not re-exported by `vue`
    /// ```
    PreferImportFromVue,
    vue,
    correctness,
    recommended,
    fix,
    version = "1.20.0",
    short_description = "Enforce imports from `vue` instead of `@vue/*`.",
);

const VUE_MODULES: &[&str; 4] =
    &["@vue/reactivity", "@vue/runtime-core", "@vue/runtime-dom", "@vue/shared"];

/// Names re-exported by the `vue` package (Vue 3), generated from its type definitions.
/// Mirrors the `vue3-export-names` list used by `eslint-plugin-vue`.
/// Sorted for binary search.
const VUE_EXPORT_NAMES: &[&str] = &[
    "AllowedAttrs",
    "AllowedComponentProps",
    "AnchorHTMLAttributes",
    "App",
    "AppConfig",
    "AppContext",
    "AreaHTMLAttributes",
    "AriaAttributes",
    "AsyncComponentLoader",
    "AsyncComponentOptions",
    "Attrs",
    "AudioHTMLAttributes",
    "BaseHTMLAttributes",
    "BaseTransition",
    "BaseTransitionProps",
    "BaseTransitionPropsValidators",
    "BlockquoteHTMLAttributes",
    "ButtonHTMLAttributes",
    "CSSProperties",
    "CanvasHTMLAttributes",
    "ClassValue",
    "ColHTMLAttributes",
    "ColgroupHTMLAttributes",
    "Comment",
    "CompatVue",
    "Component",
    "ComponentCustomElementInterface",
    "ComponentCustomOptions",
    "ComponentCustomProperties",
    "ComponentCustomProps",
    "ComponentInjectOptions",
    "ComponentInstance",
    "ComponentInternalInstance",
    "ComponentObjectPropsOptions",
    "ComponentOptions",
    "ComponentOptionsBase",
    "ComponentOptionsMixin",
    "ComponentOptionsWithArrayProps",
    "ComponentOptionsWithObjectProps",
    "ComponentOptionsWithoutProps",
    "ComponentPropsOptions",
    "ComponentProvideOptions",
    "ComponentPublicInstance",
    "ComponentTypeEmits",
    "ComputedGetter",
    "ComputedOptions",
    "ComputedRef",
    "ComputedSetter",
    "ConcreteComponent",
    "CreateAppFunction",
    "CreateComponentPublicInstance",
    "CreateComponentPublicInstanceWithMixins",
    "CustomElementOptions",
    "CustomRefFactory",
    "DataHTMLAttributes",
    "DebuggerEvent",
    "DebuggerEventExtraInfo",
    "DebuggerOptions",
    "DeepReadonly",
    "DefineComponent",
    "DefineProps",
    "DefineSetupFnComponent",
    "DelHTMLAttributes",
    "DeprecationTypes",
    "DetailsHTMLAttributes",
    "DialogHTMLAttributes",
    "Directive",
    "DirectiveArguments",
    "DirectiveBinding",
    "DirectiveHook",
    "DirectiveModifiers",
    "EffectScheduler",
    "EffectScope",
    "ElementNamespace",
    "EmbedHTMLAttributes",
    "EmitFn",
    "EmitsOptions",
    "EmitsToProps",
    "ErrorCodes",
    "Events",
    "ExtractDefaultPropTypes",
    "ExtractPropTypes",
    "ExtractPublicPropTypes",
    "FieldsetHTMLAttributes",
    "FormHTMLAttributes",
    "Fragment",
    "FunctionDirective",
    "FunctionPlugin",
    "FunctionalComponent",
    "GlobalComponents",
    "GlobalDirectives",
    "HMRRuntime",
    "HTMLAttributes",
    "HtmlHTMLAttributes",
    "HydrationRenderer",
    "HydrationStrategy",
    "HydrationStrategyFactory",
    "IframeHTMLAttributes",
    "ImgHTMLAttributes",
    "InjectionKey",
    "InputAutoCompleteAttribute",
    "InputHTMLAttributes",
    "InputTypeHTMLAttribute",
    "InsHTMLAttributes",
    "IntrinsicElementAttributes",
    "KeepAlive",
    "KeepAliveProps",
    "KeygenHTMLAttributes",
    "LabelHTMLAttributes",
    "LegacyConfig",
    "LiHTMLAttributes",
    "LinkHTMLAttributes",
    "MapHTMLAttributes",
    "MaybeRef",
    "MaybeRefOrGetter",
    "MediaHTMLAttributes",
    "MenuHTMLAttributes",
    "MetaHTMLAttributes",
    "MeterHTMLAttributes",
    "MethodOptions",
    "ModelRef",
    "MultiWatchSources",
    "NativeElements",
    "ObjectDirective",
    "ObjectEmitsOptions",
    "ObjectHTMLAttributes",
    "ObjectPlugin",
    "OlHTMLAttributes",
    "OptgroupHTMLAttributes",
    "OptionHTMLAttributes",
    "OptionMergeFunction",
    "OutputHTMLAttributes",
    "ParamHTMLAttributes",
    "Plugin",
    "ProgressHTMLAttributes",
    "Prop",
    "PropType",
    "PublicProps",
    "QuoteHTMLAttributes",
    "Raw",
    "Reactive",
    "ReactiveEffect",
    "ReactiveEffectOptions",
    "ReactiveEffectRunner",
    "ReactiveFlags",
    "Ref",
    "RenderFunction",
    "Renderer",
    "RendererElement",
    "RendererNode",
    "RendererOptions",
    "ReservedProps",
    "RootHydrateFunction",
    "RootRenderFunction",
    "RuntimeCompilerOptions",
    "SVGAttributes",
    "ScriptHTMLAttributes",
    "SelectHTMLAttributes",
    "SetupContext",
    "ShallowReactive",
    "ShallowRef",
    "ShallowUnwrapRef",
    "ShortEmitsToObject",
    "Slot",
    "Slots",
    "SlotsType",
    "SourceHTMLAttributes",
    "Static",
    "StyleHTMLAttributes",
    "StyleValue",
    "Suspense",
    "SuspenseBoundary",
    "SuspenseProps",
    "TableHTMLAttributes",
    "TdHTMLAttributes",
    "Teleport",
    "TeleportProps",
    "TemplateRef",
    "Text",
    "TextareaHTMLAttributes",
    "ThHTMLAttributes",
    "TimeHTMLAttributes",
    "ToRef",
    "ToRefs",
    "TrackHTMLAttributes",
    "TrackOpTypes",
    "Transition",
    "TransitionGroup",
    "TransitionGroupProps",
    "TransitionHooks",
    "TransitionProps",
    "TransitionState",
    "TriggerOpTypes",
    "UnwrapNestedRefs",
    "UnwrapRef",
    "VNode",
    "VNodeArrayChildren",
    "VNodeChild",
    "VNodeNormalizedChildren",
    "VNodeProps",
    "VNodeRef",
    "VNodeTypes",
    "VideoHTMLAttributes",
    "VueElement",
    "VueElementConstructor",
    "WatchCallback",
    "WatchEffect",
    "WatchEffectOptions",
    "WatchHandle",
    "WatchOptions",
    "WatchOptionsBase",
    "WatchSource",
    "WatchStopHandle",
    "WebViewHTMLAttributes",
    "WritableComputedOptions",
    "WritableComputedRef",
    "callWithAsyncErrorHandling",
    "callWithErrorHandling",
    "camelize",
    "capitalize",
    "cloneVNode",
    "compile",
    "compileToFunction",
    "computed",
    "createApp",
    "createBaseVNode",
    "createBlock",
    "createCommentVNode",
    "createElementBlock",
    "createElementVNode",
    "createHydrationRenderer",
    "createRenderer",
    "createSSRApp",
    "createSlots",
    "createStaticVNode",
    "createTextVNode",
    "createVNode",
    "customRef",
    "defineAsyncComponent",
    "defineComponent",
    "defineCustomElement",
    "defineEmits",
    "defineExpose",
    "defineModel",
    "defineOptions",
    "defineProps",
    "defineSSRCustomElement",
    "defineSlots",
    "devtools",
    "effect",
    "effectScope",
    "getCurrentInstance",
    "getCurrentScope",
    "getCurrentWatcher",
    "getTransitionRawChildren",
    "guardReactiveProps",
    "h",
    "handleError",
    "hasInjectionContext",
    "hydrate",
    "hydrateOnIdle",
    "hydrateOnInteraction",
    "hydrateOnMediaQuery",
    "hydrateOnVisible",
    "initCustomFormatter",
    "inject",
    "isMemoSame",
    "isProxy",
    "isReactive",
    "isReadonly",
    "isRef",
    "isRuntimeOnly",
    "isShallow",
    "isVNode",
    "markRaw",
    "mergeProps",
    "nextTick",
    "nodeOps",
    "normalizeClass",
    "normalizeProps",
    "normalizeStyle",
    "onActivated",
    "onBeforeMount",
    "onBeforeUnmount",
    "onBeforeUpdate",
    "onDeactivated",
    "onErrorCaptured",
    "onMounted",
    "onRenderTracked",
    "onRenderTriggered",
    "onScopeDispose",
    "onServerPrefetch",
    "onUnmounted",
    "onUpdated",
    "onWatcherCleanup",
    "openBlock",
    "patchProp",
    "popScopeId",
    "provide",
    "proxyRefs",
    "pushScopeId",
    "queuePostFlushCb",
    "reactive",
    "readonly",
    "ref",
    "registerRuntimeCompiler",
    "render",
    "renderList",
    "renderSlot",
    "resolveComponent",
    "resolveDirective",
    "resolveDynamicComponent",
    "resolveTransitionHooks",
    "setBlockTracking",
    "setDevtoolsHook",
    "setTransitionHooks",
    "shallowReactive",
    "shallowReadonly",
    "shallowRef",
    "ssrContextKey",
    "stop",
    "toDisplayString",
    "toHandlerKey",
    "toHandlers",
    "toRaw",
    "toRef",
    "toRefs",
    "toValue",
    "transformVNodeArgs",
    "triggerRef",
    "unref",
    "useAttrs",
    "useCssModule",
    "useCssVars",
    "useHost",
    "useId",
    "useModel",
    "useSSRContext",
    "useShadowRoot",
    "useSlots",
    "useTemplateRef",
    "useTransitionState",
    "vModelCheckbox",
    "vModelDynamic",
    "vModelRadio",
    "vModelSelect",
    "vModelText",
    "vShow",
    "version",
    "warn",
    "watch",
    "watchEffect",
    "watchPostEffect",
    "watchSyncEffect",
    "withCtx",
    "withDefaults",
    "withDirectives",
    "withKeys",
    "withMemo",
    "withModifiers",
    "withScopeId",
];
/// `Some` name for named imports/exports, `None` for default and namespace imports,
/// which have no name that `vue` could re-export.
fn import_specifier_name<'a>(specifier: &'a ImportDeclarationSpecifier<'_>) -> Option<&'a str> {
    match specifier {
        ImportDeclarationSpecifier::ImportSpecifier(specifier) => {
            module_export_name(&specifier.imported)
        }
        ImportDeclarationSpecifier::ImportDefaultSpecifier(_)
        | ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => None,
    }
}

fn module_export_name<'a>(name: &'a ModuleExportName<'_>) -> Option<&'a str> {
    match name {
        ModuleExportName::IdentifierName(ident) => Some(ident.name.as_str()),
        ModuleExportName::IdentifierReference(ident) => Some(ident.name.as_str()),
        ModuleExportName::StringLiteral(lit) => lit.value.as_str(),
    }
}

fn is_vue_module(source: &StringLiteral<'_>) -> bool {
    source.value.as_str().is_some_and(|name| VUE_MODULES.contains(&name))
}

fn reexported_by_vue(name: Option<&str>) -> bool {
    name.is_some_and(|name| VUE_EXPORT_NAMES.binary_search(&name).is_ok())
}

fn report(ctx: &LintContext<'_>, source: &StringLiteral<'_>, fixable: bool) {
    if fixable {
        ctx.diagnostic_with_fix(prefer_import_from_vue_diagnostic(source.span), |fixer| {
            fixer.replace(source.span, "'vue'".to_string())
        });
    } else {
        ctx.diagnostic(prefer_import_from_vue_diagnostic(source.span));
    }
}

impl Rule for PreferImportFromVue {
    fn run<'a>(&self, node: &crate::AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            // `import { a, b } from '@vue/...'`, `import def from '@vue/...'`,
            // `import * as ns from '@vue/...'`, `import '@vue/...'`
            AstKind::ImportDeclaration(decl) => {
                let (source, specifiers) = (&decl.source, &decl.specifiers);

                if !is_vue_module(source) {
                    return;
                }

                let Some(specifiers) = specifiers else {
                    // bare import: nothing to check, always safe to fix
                    report(ctx, source, true);
                    return;
                };

                // Default and namespace imports have no imported name that `vue`
                // could re-export, so they are always reported, but never fixed.
                let mut has_unnamed = false;
                let mut has_reexported = false;
                let mut all_reexported = true;
                for specifier in specifiers {
                    let name = import_specifier_name(specifier);
                    if name.is_none() {
                        has_unnamed = true;
                        all_reexported = false;
                    } else if reexported_by_vue(name) {
                        has_reexported = true;
                    } else {
                        all_reexported = false;
                    }
                }

                if has_reexported || has_unnamed || specifiers.is_empty() {
                    report(ctx, source, all_reexported);
                }
            }
            // `export { a, b } from '@vue/...'`
            AstKind::ExportFromDeclaration(decl) => {
                let (source, specifiers) = (&decl.source, &decl.specifiers);

                if !is_vue_module(source) {
                    return;
                }

                let mut has_reexported = false;
                let mut all_reexported = true;
                for specifier in specifiers {
                    let name = module_export_name(&specifier.local);
                    if reexported_by_vue(name) {
                        has_reexported = true;
                    } else {
                        all_reexported = false;
                    }
                }

                if has_reexported || specifiers.is_empty() {
                    report(ctx, source, all_reexported);
                }
            }
            // `export * from '@vue/...'`, `export * as ns from '@vue/...'`
            AstKind::ExportAllDeclaration(decl) => {
                let source = &decl.source;

                if is_vue_module(source) {
                    // which names are re-exported is not statically known,
                    // so this is never auto-fixed
                    report(ctx, source, false);
                }
            }
            _ => {}
        }
    }

    fn should_run(&self, ctx: &crate::context::ContextHost) -> bool {
        !ctx.source_type().is_typescript_definition()
    }
}

#[test]
fn test() {
    use std::path::PathBuf;

    use crate::tester::Tester;

    let pass = vec![
        ("import { createApp } from 'vue'", None, None, None),
        ("import { ref, reactive } from '@vue/composition-api'", None, None, None),
        // names not re-exported by `vue` must be imported from `@vue/shared`
        ("import { escapeHtml, isArray } from '@vue/shared'", None, None, None),
        ("export { escapeHtml } from '@vue/shared'", None, None, None),
        // unknown names are not re-exported by `vue`
        ("import { unknown } from '@vue/reactivity'", None, None, None),
        ("import { unknown } from '@vue/runtime-dom'", None, None, None),
        ("export { unknown } from '@vue/reactivity'", None, None, None),
        ("export { unknown } from '@vue/runtime-dom'", None, None, None),
        ("export { createApp } from 'vue'", None, None, None),
        ("export * from 'vue'", None, None, None),
        ("import Foo from 'foo'", None, None, None),
        (
            "import { createApp } from 'vue'
			    export { createApp }",
            None,
            None,
            None,
        ),
        (
            "import { unknown } from '@vue/runtime-dom'",
            None,
            None,
            Some(PathBuf::from("test.d.ts")),
        ),
        (
            "<script setup>
                import { escapeHtml, isArray } from '@vue/shared'
            </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
    ];

    let fail = vec![
        ("import { createApp } from '@vue/runtime-dom'", None, None, None),
        ("import { computed } from '@vue/runtime-core'", None, None, None),
        ("import { computed } from '@vue/reactivity'", None, None, None),
        ("import { normalizeClass } from '@vue/shared'", None, None, None),
        ("import '@vue/shared'", None, None, None),
        ("import unknown from '@vue/reactivity'", None, None, None),
        ("import unknown from '@vue/runtime-dom'", None, None, None),
        ("import * as Foo from '@vue/reactivity'", None, None, None),
        ("import * as Foo from '@vue/runtime-dom'", None, None, None),
        // a name `vue` re-exports plus one it does not: reported, but not fixable
        ("import { normalizeClass, escapeHtml } from '@vue/shared'", None, None, None),
        ("export * from '@vue/reactivity'", None, None, None),
        ("export * from '@vue/runtime-dom'", None, None, None),
        ("export { computed } from '@vue/reactivity'", None, None, None),
        ("export { computed } from '@vue/runtime-dom'", None, None, None),
        // the issue's reproduction: one diagnostic per declaration
        (
            "import { escapeHtml, isArray } from '@vue/shared'
import { normalizeClass } from '@vue/shared'
import { ref } from '@vue/runtime-core'

console.warn(escapeHtml, isArray, normalizeClass, ref)",
            None,
            None,
            None,
        ),
        (
            "<script setup>
                import { normalizeClass } from '@vue/shared'
            </script>",
            None,
            None,
            Some(PathBuf::from("test.vue")),
        ),
    ];

    let fix = vec![
        ("import { createApp } from '@vue/runtime-dom'", "import { createApp } from 'vue'", None),
        ("import { computed } from '@vue/runtime-core'", "import { computed } from 'vue'", None),
        ("import { computed } from '@vue/reactivity'", "import { computed } from 'vue'", None),
        (
            "import { normalizeClass } from '@vue/shared'",
            "import { normalizeClass } from 'vue'",
            None,
        ),
        ("import '@vue/shared'", "import 'vue'", None),
        ("export { computed } from '@vue/reactivity'", "export { computed } from 'vue'", None),
        ("export { computed } from '@vue/runtime-dom'", "export { computed } from 'vue'", None),
    ];
    Tester::new(PreferImportFromVue::NAME, PreferImportFromVue::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
