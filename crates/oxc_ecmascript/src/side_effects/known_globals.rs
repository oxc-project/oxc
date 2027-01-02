//! Known global identifiers, properties, and methods for side-effect analysis.
//!
//! This module contains lookup tables that classify JavaScript globals by their
//! side-effect behavior: whether accessing them, reading their properties, or
//! calling their methods is side-effect-free.

use oxc_ast::ast::*;
use oxc_compat::ESFeature;
use oxc_regular_expression::{
    LiteralParser, Options, RegexUnsupportedFlags, RegexUnsupportedPatterns, ast::Pattern,
    has_unsupported_regular_expression_flags, has_unsupported_regular_expression_pattern,
};

use crate::{
    DetermineValueType, GlobalContext, ToBigInt, ToJsString, ToNumber,
    to_primitive::{ToPrimitive, ToPrimitiveResult},
};

use super::context::MayHaveSideEffectsContext;

/// Whether ToIndex succeeds for a known length, with no options argument.
/// Backing-store allocation failures are ignored under the minifier's allocation assumption.
fn is_valid_array_buffer<'a>(args: &[Argument<'a>], ctx: &impl GlobalContext<'a>) -> bool {
    let value = match args {
        [] => return true,
        [arg] => arg.as_expression().and_then(|expr| expr.to_number(ctx)),
        _ => return false,
    };
    value.is_some_and(|value| {
        value.is_nan() || (0.0..=9_007_199_254_740_991.0).contains(&value.trunc())
    })
}

/// Validate that a RegExp constructor call cannot throw on the target engines.
///
/// Returns `true` if the pattern and flags are valid and supported by the target engines
/// (pure/side-effect free), and `false` if invalid, unsupported, or not statically known.
///
/// A modern parser accepting a pattern is not enough: constructor calls are commonly used for
/// feature detection, and valid newer syntax can still throw a `SyntaxError` on an older engine.
///
/// See <https://github.com/oxc-project/oxc/issues/18050>
pub fn is_valid_regexp<'a>(
    args: &[Argument<'a>],
    ctx: &impl MayHaveSideEffectsContext<'a>,
) -> bool {
    // Extract pattern from first argument
    let (pattern, is_regexp_literal) = match args.first() {
        // No arguments: `RegExp()` is valid, returns /(?:)/
        None => ("", false),
        Some(arg) => match arg.as_expression() {
            // A RegExp literal is already known to contain a valid pattern. Replacement flags are
            // validated below because support for that constructor form varies by target.
            Some(Expression::RegExpLiteral(_)) => ("", true),
            // String literal: extract the pattern to validate
            Some(Expression::StringLiteral(s)) => {
                let Some(pattern) = s.value.as_str() else { return false };
                (pattern, false)
            }
            // Non-literal argument: can't statically determine, assume side effects
            _ => return false,
        },
    };

    // Extract flags from second argument
    let flags = match args.get(1) {
        None => None,
        Some(arg) => match arg.as_expression() {
            Some(Expression::StringLiteral(s)) => {
                let Some(flags) = s.value.as_str() else { return false };
                Some(flags)
            }
            // Non-literal flags: can't statically determine, assume side effects
            _ => return false,
        },
    };

    if is_regexp_literal {
        // ES5 throws whenever a RegExp object and flags are both supplied.
        return regexp_flags_are_supported(flags.unwrap_or_default(), ctx)
            && (flags.is_none()
                || supports_es_feature(ctx, ESFeature::ES2015RegExpConstructorCanAlterFlags));
    }

    // The parser performs complete syntax validation beyond the compatibility checks above.
    let allocator = oxc_allocator::Allocator::default();
    LiteralParser::new(&allocator, pattern, flags, Options::default())
        .parse()
        .is_ok_and(|pattern| is_regexp_syntax_supported(&pattern, flags.unwrap_or_default(), ctx))
}

/// Whether parsed RegExp syntax is supported by every configured target.
pub fn is_regexp_syntax_supported<'a>(
    pattern: &Pattern<'_>,
    flags: &str,
    ctx: &impl MayHaveSideEffectsContext<'a>,
) -> bool {
    regexp_flags_are_supported(flags, ctx)
        && !has_unsupported_regular_expression_pattern(pattern, &unsupported_regexp_patterns(ctx))
}

fn regexp_flags_are_supported<'a>(flags: &str, ctx: &impl MayHaveSideEffectsContext<'a>) -> bool {
    !has_unsupported_regular_expression_flags(flags, &unsupported_regexp_flags(ctx))
}

fn unsupported_regexp_flags<'a>(ctx: &impl MayHaveSideEffectsContext<'a>) -> RegexUnsupportedFlags {
    RegexUnsupportedFlags {
        sticky: !supports_es_feature(ctx, ESFeature::ES2015StickyRegex),
        unicode: !supports_es_feature(ctx, ESFeature::ES2015UnicodeRegex),
        dot_all: !supports_es_feature(ctx, ESFeature::ES2018DotallRegex),
        match_indices: !supports_es_feature(ctx, ESFeature::ES2022MatchIndicesRegex),
        unicode_sets: !supports_es_feature(ctx, ESFeature::ES2024UnicodeSetsRegex),
    }
}

fn unsupported_regexp_patterns<'a>(
    ctx: &impl MayHaveSideEffectsContext<'a>,
) -> RegexUnsupportedPatterns {
    RegexUnsupportedPatterns {
        named_capture_groups: !supports_es_feature(ctx, ESFeature::ES2018NamedCapturingGroupsRegex),
        duplicate_named_capture_groups: !supports_es_feature(
            ctx,
            ESFeature::ES2025DuplicateNamedCapturingGroupsRegex,
        ),
        unicode_property_escapes: !supports_es_feature(ctx, ESFeature::ES2018UnicodePropertyRegex),
        look_behind_assertions: !supports_es_feature(ctx, ESFeature::ES2018LookbehindRegex),
        pattern_modifiers: !supports_es_feature(ctx, ESFeature::ES2025RegexpModifiers),
    }
}

fn supports_es_feature<'a>(ctx: &impl MayHaveSideEffectsContext<'a>, feature: ESFeature) -> bool {
    ctx.engine_targets().is_some_and(|target| target.supports_es_feature(feature))
}

/// Whether invoking a known global as a function is side-effect-free for these arguments.
/// The caller must establish that the callee is this global and check argument evaluation separately.
pub(super) fn is_pure_global_function<'a>(
    name: &str,
    args: &[Argument<'a>],
    ctx: &impl MayHaveSideEffectsContext<'a>,
) -> bool {
    match name {
        // Number(Symbol()), Symbol(Symbol()), and Error(Symbol()) throw on coercion.
        "Number" | "Symbol" => !first_arg_may_be_symbol(args, ctx),
        name if is_error_constructor(name) => is_pure_error_constructor(args, ctx),
        "BigInt" => {
            // BigInt requires a valid value and can execute user code during ToPrimitive.
            let Some(expr) = args.first().and_then(Argument::as_expression) else { return false };
            !matches!(
                expr.to_primitive(ctx),
                ToPrimitiveResult::Undetermined
                    | ToPrimitiveResult::Undefined
                    | ToPrimitiveResult::Null
                    | ToPrimitiveResult::Symbol
            ) && expr.to_big_int(ctx).is_some()
        }
        "decodeURI" | "decodeURIComponent" => is_pure_uri_call(args, true, ctx),
        "encodeURI" | "encodeURIComponent" => is_pure_uri_call(args, false, ctx),
        // ToNumber throws on a BigInt; ToString-coercing globals accept it.
        "isNaN" | "isFinite" => !any_arg_throws_to_number(args, ctx),
        // Only the radix undergoes ToNumber. A spread can supply it or shift
        // a later argument into its position.
        "parseInt" => match args {
            [Argument::SpreadElement(_), ..] | [_, Argument::SpreadElement(_), ..] => false,
            [_, radix, ..] => !any_arg_throws_to_number(std::slice::from_ref(radix), ctx),
            _ => true,
        },
        "RegExp" => is_valid_regexp(args, ctx),
        // String() accepts Symbols, Date() ignores its arguments, and the other
        // coercions are pure under the existing coercion-method assumptions.
        "Date" | "Boolean" | "Object" | "String" | "escape" | "parseFloat" => true,
        _ => false,
    }
}

fn is_pure_uri_call<'a>(args: &[Argument<'a>], decode: bool, ctx: &impl GlobalContext<'a>) -> bool {
    args.first().is_none_or(|arg| {
        arg.as_expression().and_then(|expr| expr.to_js_string(ctx)).is_some_and(|value| {
            // ToJsString returns UTF-8, so success excludes the lone surrogates
            // that make encoding throw. Decoding percent escapes additionally
            // needs UTF-8 validation; leave it to constant folding.
            !decode || !value.contains('%')
        })
    })
}

/// Whether invoking a known global with `new` is side-effect-free for these arguments.
///
/// The caller must establish that the callee is this global. This excludes argument
/// evaluation: callers must preserve its effects separately.
/// Returns false for unknown constructors and arguments that cannot be proven safe,
/// subject to the existing coercion and allocation assumptions.
pub fn is_pure_global_constructor<'a>(
    name: &str,
    args: &[Argument<'a>],
    ctx: &impl MayHaveSideEffectsContext<'a>,
) -> bool {
    match name {
        // ToString(Symbol) and ToNumeric(Symbol) throw. Both constructors accept BigInt.
        "String" | "Number" => !first_arg_may_be_symbol(args, ctx),
        "ArrayBuffer" => is_valid_array_buffer(args, ctx),
        "DataView" => matches!(args, [Argument::NewExpression(buffer)]
            if ctx.is_global_expr("ArrayBuffer", &buffer.callee)),
        "Date" => args
            .iter()
            .take(7)
            .all(|arg| coercion_type(arg, ctx).is_symbol_or_bigint() == Some(false)),
        name if is_error_constructor(name) => is_pure_error_constructor(args, ctx),
        "AggregateError" => match args {
            [Argument::ArrayExpression(_)] => true,
            [arg] => arg.as_expression().is_some_and(|e| e.value_type(ctx).is_string()),
            _ => false,
        },
        name if is_typed_array_constructor(name) => {
            // Negative lengths throw even when maximum allocation errors are ignored.
            args.is_empty() || matches!(args, [Argument::NumericLiteral(lit)] if lit.value >= 0.0)
        }
        "RegExp" => is_valid_regexp(args, ctx),
        "Object" | "Boolean" => true,
        "Map" | "WeakMap" | "Set" | "WeakSet" => is_pure_collection_constructor(name, args, ctx),
        _ => false,
    }
}

fn is_pure_error_constructor<'a>(args: &[Argument<'a>], ctx: &impl GlobalContext<'a>) -> bool {
    // Reading options.cause can invoke a getter or a proxy trap.
    args.len() <= 1 && !first_arg_may_be_symbol(args, ctx)
}

fn coercion_type<'a>(arg: &Argument<'a>, ctx: &impl GlobalContext<'a>) -> ToPrimitiveResult {
    // Array stringification can throw on a Symbol element before producing a string.
    if matches!(arg, Argument::ArrayExpression(array) if !array.elements.is_empty()) {
        return ToPrimitiveResult::Undetermined;
    }
    arg.as_expression().map_or(ToPrimitiveResult::Undetermined, |expr| expr.to_primitive(ctx))
}

pub(super) fn is_pure_typed_array_of<'a>(
    name: &str,
    args: &[Argument<'a>],
    ctx: &impl GlobalContext<'a>,
) -> bool {
    let bigint = matches!(name, "BigInt64Array" | "BigUint64Array");
    args.iter().all(|arg| match coercion_type(arg, ctx) {
        // Unknown arguments are assumed safe, but coercing a known object can throw.
        ToPrimitiveResult::Undetermined => {
            let Some(expr) = arg.as_expression() else { return false };
            if let Expression::CallExpression(call) = expr
                && let Some(id) = call.callee.get_identifier_reference()
                && id.name == "Symbol"
                && ctx.is_global_reference(id)
            {
                return false;
            }
            expr.value_type(ctx).is_undetermined()
        }
        ToPrimitiveResult::Symbol => false,
        ToPrimitiveResult::BigInt => bigint,
        ToPrimitiveResult::Boolean => true,
        ToPrimitiveResult::String if bigint => {
            arg.as_expression().is_some_and(|expr| expr.to_big_int(ctx).is_some())
        }
        // ToBigInt rejects even integral Numbers.
        _ => !bigint,
    })
}

fn first_arg_may_be_symbol<'a>(args: &[Argument<'a>], ctx: &impl GlobalContext<'a>) -> bool {
    args.first().is_some_and(|arg| coercion_type(arg, ctx).is_symbol() != Some(false))
}

/// Whether any argument is provably a BigInt, for which `ToNumber` throws a `TypeError`.
///
/// A Symbol argument also throws, but oxc can never prove a value is a Symbol (there is
/// no `ValueType::Symbol`), so — like esbuild — that case is left droppable to avoid
/// keeping every `Math.abs(x)` / `isNaN(x)` on an undetermined argument.
pub(super) fn any_arg_throws_to_number<'a>(
    args: &[Argument<'a>],
    ctx: &impl MayHaveSideEffectsContext<'a>,
) -> bool {
    args.iter().any(|arg| arg.as_expression().is_some_and(|e| e.value_type(ctx).is_bigint()))
}

/// Whether the name is an Error constructor.
///
/// See <https://tc39.es/ecma262/multipage/fundamental-objects.html#sec-native-error-types-used-in-this-standard> for the list of native errors.
#[rustfmt::skip]
pub fn is_error_constructor(name: &str) -> bool {
    matches!(name, "Error" | "EvalError" | "RangeError" | "ReferenceError"
            | "SyntaxError" | "TypeError" | "URIError")
}

/// Whether the name matches any TypedArray constructor name.
///
/// See <https://tc39.es/ecma262/multipage/indexed-collections.html#sec-typedarray-objects> for the list of TypedArrays.
#[rustfmt::skip]
pub fn is_typed_array_constructor(name: &str) -> bool {
    matches!(name, "Int8Array" | "Uint8Array" | "Uint8ClampedArray"
            | "Int16Array" | "Uint16Array" | "Int32Array" | "Uint32Array"
            | "Float32Array" | "Float64Array" | "BigInt64Array" | "BigUint64Array")
}

fn is_pure_collection_constructor<'a>(
    name: &str,
    args: &[Argument<'a>],
    ctx: &impl GlobalContext<'a>,
) -> bool {
    let Some(arg) = args.first() else { return true };
    let Some(expr) = arg.as_expression() else { return false };
    match expr {
        Expression::ArrayExpression(array) => {
            let is_object = |element: &ArrayExpressionElement<'a>| {
                element.as_expression().is_some_and(|key| key.value_type(ctx).is_object())
            };
            match name {
                "Set" => true,
                "WeakSet" => array.elements.iter().all(is_object),
                "Map" | "WeakMap" => array.elements.iter().all(|element| {
                    let ArrayExpressionElement::ArrayExpression(entry) = element else {
                        return false;
                    };
                    name == "Map" || entry.elements.first().is_some_and(is_object)
                }),
                _ => unreachable!(),
            }
        }
        Expression::StringLiteral(s) => name == "Set" || s.value.is_empty(),
        _ => {
            let ty = expr.value_type(ctx);
            ty.is_null_or_undefined() || (name == "Set" && ty.is_string())
        }
    }
}

/// Whether an unshadowed built-in callee can be read before evaluating an initializer.
/// Some constructors are absent from the globals assumed to exist on all targets.
pub fn is_stable_builtin_callee(name: &str) -> bool {
    (is_known_global_constructor(name)
        || matches!(
            name,
            "decodeURI"
                | "decodeURIComponent"
                | "encodeURI"
                | "encodeURIComponent"
                | "isFinite"
                | "isNaN"
                | "parseFloat"
                | "parseInt"
        ))
        && is_known_global_identifier(name)
}

/// Whether the name matches any known global constructors.
///
/// <https://tc39.es/ecma262/multipage/global-object.html#sec-constructor-properties-of-the-global-object>
pub(super) fn is_known_global_constructor(name: &str) -> bool {
    // technically, we need to exclude the constructors that are not supported by the target
    matches!(
        name,
        "AggregateError"
            | "Array"
            | "ArrayBuffer"
            | "BigInt"
            | "BigInt64Array"
            | "BigUint64Array"
            | "Boolean"
            | "DataView"
            | "Date"
            | "Error"
            | "EvalError"
            | "FinalizationRegistry"
            | "Float32Array"
            | "Float64Array"
            | "Function"
            | "Int8Array"
            | "Int16Array"
            | "Int32Array"
            | "Iterator"
            | "Map"
            | "Number"
            | "Object"
            | "Promise"
            | "Proxy"
            | "RangeError"
            | "ReferenceError"
            | "RegExp"
            | "Set"
            | "SharedArrayBuffer"
            | "String"
            | "Symbol"
            | "SyntaxError"
            | "TypeError"
            | "Uint8Array"
            | "Uint8ClampedArray"
            | "Uint16Array"
            | "Uint32Array"
            | "URIError"
            | "WeakMap"
            | "WeakSet"
    )
}

/// Whether the name matches any known global identifier that is side-effect-free to access.
///
/// This list is ported from Rolldown's `GLOBAL_IDENT` set, which mirrors Rollup's `knownGlobals`.
/// It includes browser/host-specific APIs (e.g. `document`, `window`, DOM classes) intentionally,
/// matching Rollup's behavior of assuming these globals exist in the target environment.
/// `NaN`, `Infinity`, `undefined` are excluded since they are already handled as special cases.
pub(super) fn is_known_global_identifier(name: &str) -> bool {
    KNOWN_GLOBAL_IDENTIFIERS.binary_search(&name).is_ok()
}

/// Sorted table backing [`is_known_global_identifier`].
///
/// A binary search over a static table compiles to a fraction of the code a `matches!` over
/// hundreds of string literals expands to while keeping lookups logarithmic. Keep the entries
/// sorted (byte order) and unique; the table is checked in a test.
#[rustfmt::skip]
static KNOWN_GLOBAL_IDENTIFIERS: &[&str] = &[
    "AbortController", "AbortSignal", "AggregateError", "AnalyserNode", "Animation",
    "AnimationEffect", "AnimationEvent", "AnimationPlaybackEvent", "AnimationTimeline", "Array",
    "ArrayBuffer", "Attr", "Audio", "AudioBuffer", "AudioBufferSourceNode", "AudioDestinationNode",
    "AudioListener", "AudioNode", "AudioParam", "AudioProcessingEvent", "AudioScheduledSourceNode",
    "BarProp", "BeforeUnloadEvent", "BigInt", "BigInt64Array", "BigUint64Array",
    "BiquadFilterNode", "Blob", "BlobEvent", "Boolean",
    "ByteLengthQueuingStrategy", "CDATASection", "CSS", "CSSAnimation", "CSSFontFaceRule",
    "CSSImportRule", "CSSKeyframeRule", "CSSKeyframesRule", "CSSMediaRule", "CSSNamespaceRule",
    "CSSPageRule", "CSSRule", "CSSRuleList", "CSSStyleDeclaration", "CSSStyleRule",
    "CSSStyleSheet", "CSSSupportsRule", "CSSTransition", "CanvasGradient", "CanvasPattern",
    "CanvasRenderingContext2D", "ChannelMergerNode", "ChannelSplitterNode", "CharacterData",
    "ClipboardEvent", "CloseEvent", "Comment", "CompositionEvent", "ConvolverNode",
    "CountQueuingStrategy", "Crypto", "CustomElementRegistry", "CustomEvent", "DOMException",
    "DOMImplementation", "DOMMatrix", "DOMMatrixReadOnly", "DOMParser", "DOMPoint",
    "DOMPointReadOnly", "DOMQuad", "DOMRect", "DOMRectList", "DOMRectReadOnly", "DOMStringList",
    "DOMStringMap", "DOMTokenList", "DataTransfer", "DataTransferItem", "DataTransferItemList",
    "DataView", "Date", "DelayNode", "Document", "DocumentFragment", "DocumentTimeline",
    "DocumentType", "DragEvent", "DynamicsCompressorNode", "Element", "Error", "ErrorEvent",
    "EvalError", "Event", "EventSource", "EventTarget", "File", "FileList", "FileReader",
    "Float32Array", "Float64Array", "FocusEvent", "FontFace", "FormData", "Function", "GainNode",
    "Gamepad", "GamepadButton", "GamepadEvent", "Geolocation", "GeolocationPositionError",
    "HTMLAllCollection", "HTMLAnchorElement", "HTMLAreaElement", "HTMLAudioElement",
    "HTMLBRElement", "HTMLBaseElement", "HTMLBodyElement", "HTMLButtonElement",
    "HTMLCanvasElement", "HTMLCollection", "HTMLDListElement", "HTMLDataElement",
    "HTMLDataListElement", "HTMLDetailsElement", "HTMLDirectoryElement", "HTMLDivElement",
    "HTMLDocument", "HTMLElement", "HTMLEmbedElement", "HTMLFieldSetElement", "HTMLFontElement",
    "HTMLFormControlsCollection", "HTMLFormElement", "HTMLFrameElement", "HTMLFrameSetElement",
    "HTMLHRElement", "HTMLHeadElement", "HTMLHeadingElement", "HTMLHtmlElement",
    "HTMLIFrameElement", "HTMLImageElement", "HTMLInputElement", "HTMLLIElement",
    "HTMLLabelElement", "HTMLLegendElement", "HTMLLinkElement", "HTMLMapElement",
    "HTMLMarqueeElement", "HTMLMediaElement", "HTMLMenuElement", "HTMLMetaElement",
    "HTMLMeterElement", "HTMLModElement", "HTMLOListElement", "HTMLObjectElement",
    "HTMLOptGroupElement", "HTMLOptionElement", "HTMLOptionsCollection", "HTMLOutputElement",
    "HTMLParagraphElement", "HTMLParamElement", "HTMLPictureElement", "HTMLPreElement",
    "HTMLProgressElement", "HTMLQuoteElement", "HTMLScriptElement", "HTMLSelectElement",
    "HTMLSlotElement", "HTMLSourceElement", "HTMLSpanElement", "HTMLStyleElement",
    "HTMLTableCaptionElement", "HTMLTableCellElement", "HTMLTableColElement", "HTMLTableElement",
    "HTMLTableRowElement", "HTMLTableSectionElement", "HTMLTemplateElement", "HTMLTextAreaElement",
    "HTMLTimeElement", "HTMLTitleElement", "HTMLTrackElement", "HTMLUListElement",
    "HTMLUnknownElement", "HTMLVideoElement", "HashChangeEvent", "Headers", "History", "IDBCursor",
    "IDBCursorWithValue", "IDBDatabase", "IDBFactory", "IDBIndex", "IDBKeyRange", "IDBObjectStore",
    "IDBOpenDBRequest", "IDBRequest", "IDBTransaction", "IDBVersionChangeEvent", "Image",
    "ImageData", "InputEvent", "Int16Array", "Int32Array", "Int8Array", "IntersectionObserver",
    "IntersectionObserverEntry", "Intl", "JSON", "KeyboardEvent", "KeyframeEffect", "Location",
    "Map", "Math", "MediaCapabilities", "MediaElementAudioSourceNode", "MediaEncryptedEvent",
    "MediaError", "MediaList", "MediaQueryList", "MediaQueryListEvent", "MediaRecorder",
    "MediaSource", "MediaStream", "MediaStreamAudioDestinationNode", "MediaStreamAudioSourceNode",
    "MediaStreamTrack", "MediaStreamTrackEvent", "MessageChannel", "MessageEvent", "MessagePort",
    "MimeType", "MimeTypeArray", "MouseEvent", "MutationEvent", "MutationObserver",
    "MutationRecord", "NamedNodeMap", "Navigator", "Node", "NodeFilter", "NodeIterator",
    "NodeList", "Notification", "Number", "Object", "OfflineAudioCompletionEvent", "Option",
    "OscillatorNode", "PageTransitionEvent", "Path2D", "Performance", "PerformanceEntry",
    "PerformanceMark", "PerformanceMeasure", "PerformanceNavigation", "PerformanceObserver",
    "PerformanceObserverEntryList", "PerformanceResourceTiming", "PerformanceTiming",
    "PeriodicWave", "Plugin", "PluginArray", "PointerEvent", "PopStateEvent",
    "ProcessingInstruction", "ProgressEvent", "Promise", "PromiseRejectionEvent", "Proxy",
    "RTCCertificate", "RTCDTMFSender", "RTCDTMFToneChangeEvent", "RTCDataChannel",
    "RTCDataChannelEvent", "RTCIceCandidate", "RTCPeerConnection", "RTCPeerConnectionIceEvent",
    "RTCRtpReceiver", "RTCRtpSender", "RTCRtpTransceiver", "RTCSessionDescription",
    "RTCStatsReport", "RTCTrackEvent", "RadioNodeList", "Range", "RangeError", "ReadableStream",
    "ReferenceError", "Reflect", "RegExp", "Request", "ResizeObserver", "ResizeObserverEntry",
    "Response", "SVGAElement", "SVGAngle", "SVGAnimateElement", "SVGAnimateMotionElement",
    "SVGAnimateTransformElement", "SVGAnimatedAngle", "SVGAnimatedBoolean",
    "SVGAnimatedEnumeration", "SVGAnimatedInteger", "SVGAnimatedLength", "SVGAnimatedLengthList",
    "SVGAnimatedNumber", "SVGAnimatedNumberList", "SVGAnimatedPreserveAspectRatio",
    "SVGAnimatedRect", "SVGAnimatedString", "SVGAnimatedTransformList", "SVGAnimationElement",
    "SVGCircleElement", "SVGClipPathElement", "SVGComponentTransferFunctionElement",
    "SVGDefsElement", "SVGDescElement", "SVGElement", "SVGEllipseElement", "SVGFEBlendElement",
    "SVGFEColorMatrixElement", "SVGFEComponentTransferElement", "SVGFECompositeElement",
    "SVGFEConvolveMatrixElement", "SVGFEDiffuseLightingElement", "SVGFEDisplacementMapElement",
    "SVGFEDistantLightElement", "SVGFEDropShadowElement", "SVGFEFloodElement", "SVGFEFuncAElement",
    "SVGFEFuncBElement", "SVGFEFuncGElement", "SVGFEFuncRElement", "SVGFEGaussianBlurElement",
    "SVGFEImageElement", "SVGFEMergeElement", "SVGFEMergeNodeElement", "SVGFEMorphologyElement",
    "SVGFEOffsetElement", "SVGFEPointLightElement", "SVGFESpecularLightingElement",
    "SVGFESpotLightElement", "SVGFETileElement", "SVGFETurbulenceElement", "SVGFilterElement",
    "SVGForeignObjectElement", "SVGGElement", "SVGGeometryElement", "SVGGradientElement",
    "SVGGraphicsElement", "SVGImageElement", "SVGLength", "SVGLengthList", "SVGLineElement",
    "SVGLinearGradientElement", "SVGMPathElement", "SVGMarkerElement", "SVGMaskElement",
    "SVGMatrix", "SVGMetadataElement", "SVGNumber", "SVGNumberList", "SVGPathElement",
    "SVGPatternElement", "SVGPoint", "SVGPointList", "SVGPolygonElement", "SVGPolylineElement",
    "SVGPreserveAspectRatio", "SVGRadialGradientElement", "SVGRect", "SVGRectElement",
    "SVGSVGElement", "SVGScriptElement", "SVGSetElement", "SVGStopElement", "SVGStringList",
    "SVGStyleElement", "SVGSwitchElement", "SVGSymbolElement", "SVGTSpanElement",
    "SVGTextContentElement", "SVGTextElement", "SVGTextPathElement", "SVGTextPositioningElement",
    "SVGTitleElement", "SVGTransform", "SVGTransformList", "SVGUnitTypes", "SVGUseElement",
    "SVGViewElement", "Screen", "ScriptProcessorNode", "SecurityPolicyViolationEvent", "Selection",
    "Set", "ShadowRoot", "SourceBuffer", "SourceBufferList", "SpeechSynthesisEvent",
    "SpeechSynthesisUtterance", "StaticRange", "Storage", "StorageEvent", "String", "StyleSheet",
    "StyleSheetList", "Symbol", "SyntaxError", "Text", "TextDecoder", "TextEncoder", "TextMetrics",
    "TextTrack", "TextTrackCue", "TextTrackCueList", "TextTrackList", "TimeRanges", "TrackEvent",
    "TransitionEvent", "TreeWalker", "TypeError", "UIEvent", "URIError", "URL", "URLSearchParams",
    "Uint16Array", "Uint32Array", "Uint8Array", "Uint8ClampedArray", "VTTCue", "ValidityState",
    "VisualViewport", "WaveShaperNode", "WeakMap", "WeakSet", "WebAssembly", "WebGLActiveInfo",
    "WebGLBuffer", "WebGLContextEvent", "WebGLFramebuffer", "WebGLProgram", "WebGLQuery",
    "WebGLRenderbuffer", "WebGLRenderingContext", "WebGLSampler", "WebGLShader",
    "WebGLShaderPrecisionFormat", "WebGLSync", "WebGLTexture", "WebGLUniformLocation",
    "WebKitCSSMatrix", "WebSocket", "WheelEvent", "Window", "Worker", "XMLDocument",
    "XMLHttpRequest", "XMLHttpRequestEventTarget", "XMLHttpRequestUpload", "XMLSerializer",
    "XPathEvaluator", "XPathExpression", "XPathResult", "XSLTProcessor", "alert", "atob", "blur",
    "btoa", "cancelAnimationFrame", "captureEvents", "clearInterval", "clearTimeout", "close",
    "closed", "confirm", "console", "customElements", "decodeURI", "decodeURIComponent",
    "devicePixelRatio", "document", "encodeURI", "encodeURIComponent", "escape", "event", "fetch",
    "find", "focus", "frameElement", "frames", "getComputedStyle", "getSelection", "globalThis",
    "history", "indexedDB", "isFinite", "isNaN", "isSecureContext", "length", "location",
    "locationbar", "matchMedia", "menubar", "moveBy", "moveTo", "name", "navigator", "onabort",
    "onafterprint", "onanimationend", "onanimationiteration", "onanimationstart", "onbeforeprint",
    "onbeforeunload", "onblur", "oncanplay", "oncanplaythrough", "onchange", "onclick",
    "oncontextmenu", "oncuechange", "ondblclick", "ondrag", "ondragend", "ondragenter",
    "ondragleave", "ondragover", "ondragstart", "ondrop", "ondurationchange", "onemptied",
    "onended", "onerror", "onfocus", "ongotpointercapture", "onhashchange", "oninput", "oninvalid",
    "onkeydown", "onkeypress", "onkeyup", "onlanguagechange", "onload", "onloadeddata",
    "onloadedmetadata", "onloadstart", "onlostpointercapture", "onmessage", "onmousedown",
    "onmouseenter", "onmouseleave", "onmousemove", "onmouseout", "onmouseover", "onmouseup",
    "onoffline", "ononline", "onpagehide", "onpageshow", "onpause", "onplay", "onplaying",
    "onpointercancel", "onpointerdown", "onpointerenter", "onpointerleave", "onpointermove",
    "onpointerout", "onpointerover", "onpointerup", "onpopstate", "onprogress", "onratechange",
    "onrejectionhandled", "onreset", "onresize", "onscroll", "onseeked", "onseeking", "onselect",
    "onstalled", "onstorage", "onsubmit", "onsuspend", "ontimeupdate", "ontoggle",
    "ontransitioncancel", "ontransitionend", "ontransitionrun", "ontransitionstart",
    "onunhandledrejection", "onunload", "onvolumechange", "onwaiting", "onwebkitanimationend",
    "onwebkitanimationiteration", "onwebkitanimationstart", "onwebkittransitionend", "onwheel",
    "open", "opener", "origin", "outerHeight", "outerWidth", "parent", "parseFloat", "parseInt",
    "performance", "personalbar", "postMessage", "print", "prompt", "queueMicrotask",
    "releaseEvents", "requestAnimationFrame", "resizeBy", "resizeTo", "screen", "screenLeft",
    "screenTop", "screenX", "screenY", "scroll", "scrollBy", "scrollTo", "scrollbars", "self",
    "setInterval", "setTimeout", "speechSynthesis", "status", "statusbar", "stop", "toolbar",
    "top", "unescape", "webkitURL", "window",
];

#[rustfmt::skip]
fn is_pure_math_method(method: &str) -> bool {
    matches!(method,
        "abs" | "acos" | "acosh" | "asin" | "asinh" | "atan" | "atan2" | "atanh"
        | "cbrt" | "ceil" | "clz32" | "cos" | "cosh" | "exp" | "expm1" | "floor"
        | "fround" | "hypot" | "imul" | "log" | "log10" | "log1p" | "log2" | "max"
        | "min" | "pow" | "random" | "round" | "sign" | "sin" | "sinh" | "sqrt"
        | "tan" | "tanh" | "trunc"
    )
}

/// Whether calling `Global.method()` is side-effect-free (given pure arguments).
///
/// This is distinct from `is_known_global_property` which checks property READ safety.
/// For example, `Object.freeze` is safe to read but NOT safe to call (it mutates).
#[rustfmt::skip]
pub(super) fn is_pure_global_method_call(object: &str, method: &str) -> bool {
    match object {
        "Array" => matches!(method, "isArray" | "of"),
        "ArrayBuffer" => method == "isView",
        "Date" => matches!(method, "now" | "parse" | "UTC"),
        "Math" => is_pure_math_method(method),
        "Number" => matches!(method, "isFinite" | "isInteger" | "isNaN" | "isSafeInteger" | "parseFloat" | "parseInt"),
        // Only `Object.is` is unconditionally pure. The introspection methods
        // (`keys`, `getOwnPropertyDescriptor`, ...) can trigger Proxy traps on their
        // target, and `Object.create` reads its `properties` argument; both are
        // handled in `CallExpression::may_have_side_effects`.
        "Object" => method == "is",
        // `String.raw(template)` reads `template.raw` and throws a TypeError on a
        // missing/non-template argument, which is never provably safe — kept as not-pure.
        // `fromCharCode`/`fromCodePoint` coerce via `ToNumber` (throw-checked in
        // `CallExpression::may_have_side_effects`).
        "String" => matches!(method, "fromCharCode" | "fromCodePoint"),
        // `Symbol.keyFor(sym)` requires a Symbol argument and throws otherwise, which is
        // never provable — kept as not-pure.
        "Symbol" => method == "for",
        // `URL.canParse(url)` has a required first argument (throws with none); the
        // arg-count check lives in `CallExpression::may_have_side_effects`.
        "URL" => method == "canParse",
        _ if is_typed_array_constructor(object) => method == "of",
        _ => false,
    }
}

/// Non-throwing data properties on `Object.prototype`.
///
/// Excludes `__proto__`, which is an accessor property.
#[rustfmt::skip]
fn is_object_prototype_property(property: &str) -> bool {
    matches!(
        property,
        "__defineGetter__" | "__defineSetter__" | "__lookupGetter__" | "__lookupSetter__"
        | "constructor" | "hasOwnProperty" | "isPrototypeOf" | "propertyIsEnumerable"
        | "toLocaleString" | "toString" | "unwatch" | "valueOf" | "watch"
    )
}

/// Non-throwing data properties on `Function.prototype` (including those inherited from
/// `Object.prototype`).
///
/// Excludes `arguments` and `caller`, which are `%ThrowTypeError%` accessors on
/// `Function.prototype` and on built-in functions.
#[rustfmt::skip]
fn is_function_prototype_property(property: &str) -> bool {
    matches!(property, "apply" | "bind" | "call" | "length" | "name")
        || is_object_prototype_property(property)
}

/// Whether a numeric literal exposes this property without running a getter.
pub fn is_number_prototype_property(property: &str) -> bool {
    is_object_prototype_property(property)
        || matches!(property, "toExponential" | "toFixed" | "toPrecision")
}

/// Whether a string literal exposes this property without running a getter.
#[rustfmt::skip]
pub fn is_string_prototype_property(property: &str) -> bool {
    is_object_prototype_property(property) || matches!(property,
        "anchor" | "at" | "big" | "blink" | "bold" | "charAt" | "charCodeAt" | "codePointAt"
        | "concat" | "endsWith" | "fixed" | "fontcolor" | "fontsize" | "includes" | "indexOf"
        | "isWellFormed" | "italics" | "lastIndexOf" | "length" | "link" | "localeCompare"
        | "match" | "matchAll" | "normalize" | "padEnd" | "padStart" | "repeat" | "replace"
        | "replaceAll" | "search" | "slice" | "small" | "split" | "startsWith" | "strike"
        | "sub" | "substr" | "substring" | "sup" | "toLocaleLowerCase" | "toLocaleUpperCase"
        | "toLowerCase" | "toUpperCase" | "toWellFormed" | "trim" | "trimEnd" | "trimLeft"
        | "trimRight" | "trimStart"
    )
}

/// Whether a property read is stable assuming ECMAScript built-ins are not patched.
/// Host APIs such as `console` may be safe to read without being stable.
pub fn is_stable_builtin_property(global: &str, property: &str) -> bool {
    (matches!(global, "JSON" | "Math" | "Reflect" | "Intl") || is_known_global_constructor(global))
        && is_known_global_property(global, property)
}

/// Whether the property read on a known global is side-effect-free.
///
/// For example, `Math.PI`, `Array.isArray`, `console.log`, `Object.keys` are all
/// side-effect-free to read. Only standard data properties (never throwing or legacy
/// accessors) are included. Reading a newer standard property on an older engine still
/// evaluates to `undefined` without side effects under the no-monkey-patching assumption.
#[rustfmt::skip]
pub(super) fn is_known_global_property(global: &str, property: &str) -> bool {
    match global {
        "Array" => matches!(property, "from" | "fromAsync" | "isArray" | "of" | "prototype")
            || is_function_prototype_property(property),
        "ArrayBuffer" => matches!(property, "isView" | "prototype")
            || is_function_prototype_property(property),
        "BigInt" => matches!(property, "asIntN" | "asUintN" | "prototype")
            || is_function_prototype_property(property),
        "AggregateError" | "Boolean" | "DataView" | "Function" | "Set" | "URLSearchParams"
        | "WeakMap" | "WeakSet" => {
            property == "prototype" || is_function_prototype_property(property)
        }
        "Date" => matches!(property, "UTC" | "now" | "parse" | "prototype")
            || is_function_prototype_property(property),
        "Error" => matches!(property, "isError" | "prototype")
            || is_function_prototype_property(property),
        "Intl" => matches!(property,
            "Collator" | "DateTimeFormat" | "DisplayNames" | "DurationFormat" | "ListFormat"
            | "Locale" | "NumberFormat" | "PluralRules" | "RelativeTimeFormat" | "Segmenter"
            | "getCanonicalLocales" | "supportedValuesOf"
        ),
        "JSON" => matches!(property, "isRawJSON" | "parse" | "rawJSON" | "stringify"),
        "Map" => matches!(property, "groupBy" | "prototype")
            || is_function_prototype_property(property),
        "Math" => matches!(property,
            "E" | "LN10" | "LN2" | "LOG10E" | "LOG2E" | "PI" | "SQRT1_2" | "SQRT2" | "f16round"
        ) || is_pure_math_method(property),
        "Number" => matches!(property,
            "EPSILON" | "MAX_SAFE_INTEGER" | "MAX_VALUE" | "MIN_SAFE_INTEGER" | "MIN_VALUE"
            | "NEGATIVE_INFINITY" | "NaN" | "POSITIVE_INFINITY"
            | "isFinite" | "isInteger" | "isNaN" | "isSafeInteger" | "parseFloat" | "parseInt"
            | "prototype"
        ) || is_function_prototype_property(property),
        "Object" => matches!(property,
            "assign" | "create" | "defineProperties" | "defineProperty" | "entries"
            | "freeze" | "fromEntries" | "getOwnPropertyDescriptor"
            | "getOwnPropertyDescriptors" | "getOwnPropertyNames"
            | "getOwnPropertySymbols" | "getPrototypeOf" | "groupBy" | "hasOwn" | "is"
            | "isExtensible"
            | "isFrozen" | "isSealed" | "keys" | "preventExtensions" | "prototype"
            | "seal" | "setPrototypeOf" | "values"
        ) || is_function_prototype_property(property),
        "Promise" => matches!(property,
            "all" | "allSettled" | "any" | "prototype" | "race" | "reject" | "resolve"
            | "try" | "withResolvers"
        ) || is_function_prototype_property(property),
        // `Proxy` has no `prototype` property.
        "Proxy" => property == "revocable" || is_function_prototype_property(property),
        "Reflect" => matches!(property,
            "apply" | "construct" | "defineProperty" | "deleteProperty" | "get"
            | "getOwnPropertyDescriptor" | "getPrototypeOf" | "has" | "isExtensible"
            | "ownKeys" | "preventExtensions" | "set" | "setPrototypeOf"
        ),
        // Excludes legacy Annex B RegExp static accessors (`input`, `$1`, etc.).
        "RegExp" => matches!(property, "escape" | "prototype")
            || is_function_prototype_property(property),
        "String" => matches!(property, "fromCharCode" | "fromCodePoint" | "prototype" | "raw")
            || is_function_prototype_property(property),
        "Symbol" => matches!(property,
            "asyncDispose" | "asyncIterator" | "dispose" | "for" | "hasInstance"
            | "isConcatSpreadable" | "iterator" | "keyFor" | "match" | "matchAll"
            | "prototype" | "replace" | "search" | "species" | "split" | "toPrimitive"
            | "toStringTag"
            | "unscopables"
        ) || is_function_prototype_property(property),
        "URL" => matches!(property,
            "canParse" | "createObjectURL" | "parse" | "prototype" | "revokeObjectURL"
        ) || is_function_prototype_property(property),
        "console" => matches!(property,
            "assert" | "clear" | "count" | "countReset" | "debug" | "dir" | "dirxml"
            | "error" | "group" | "groupCollapsed" | "groupEnd" | "info" | "log"
            | "table" | "time" | "timeEnd" | "timeLog" | "trace" | "warn"
        ),
        global if is_error_constructor(global) => {
            property == "prototype" || is_function_prototype_property(property)
        }
        global if is_typed_array_constructor(global) => {
            matches!(property, "BYTES_PER_ELEMENT" | "from" | "of" | "prototype")
                || (global == "Uint8Array" && matches!(property, "fromBase64" | "fromHex"))
                || is_function_prototype_property(property)
        }
        _ => false,
    }
}

/// Whether a 3-level property chain on a known global is side-effect-free.
///
/// For example, `Object.prototype.hasOwnProperty` and `Array.prototype.indexOf` are
/// side-effect-free to read.
///
/// Only non-throwing data properties on built-in prototypes are listed. Brand-checked
/// accessor properties that throw `TypeError` when read on the prototype itself
/// (`Function.prototype.caller`, `Function.prototype.arguments`, `Map.prototype.size`,
/// `Set.prototype.size`, `Symbol.prototype.description`, `ArrayBuffer.prototype.byteLength`,
/// `DataView.prototype.byteLength`, `%TypedArray%.prototype.length`, `URL.prototype.href`,
/// `URLSearchParams.prototype.size`, etc.) and other prototype accessors are excluded.
#[rustfmt::skip]
pub(super) fn is_known_global_property_deep(global: &str, middle: &str, property: &str) -> bool {
    if middle != "prototype" {
        return false;
    }

    match global {
        // Excludes `Object.prototype.__proto__` and `Symbol.prototype.description`.
        "Object" | "Boolean" | "BigInt" | "Symbol" => is_object_prototype_property(property),
        // Excludes `arguments` and `caller` (`%ThrowTypeError%` accessors).
        "Function" => is_function_prototype_property(property),
        "Array" => is_object_prototype_property(property) || matches!(property,
            "at" | "concat" | "copyWithin" | "entries" | "every" | "fill" | "filter" | "find"
            | "findIndex" | "findLast" | "findLastIndex" | "flat" | "flatMap" | "forEach"
            | "includes" | "indexOf" | "join" | "keys" | "lastIndexOf" | "length" | "map"
            | "pop" | "push" | "reduce" | "reduceRight" | "reverse" | "shift" | "slice"
            | "some" | "sort" | "splice" | "toReversed" | "toSorted" | "toSpliced"
            | "unshift" | "values" | "with"
        ),
        // Excludes `byteLength`, `maxByteLength`, `resizable`, `detached` (throw `TypeError`).
        "ArrayBuffer" => is_object_prototype_property(property) || matches!(property,
            "resize" | "slice" | "transfer" | "transferToFixedLength"
        ),
        // Excludes `buffer`, `byteLength`, `byteOffset` (throw `TypeError`).
        "DataView" => is_object_prototype_property(property) || matches!(property,
            "getBigInt64" | "getBigUint64" | "getFloat16" | "getFloat32" | "getFloat64"
            | "getInt16" | "getInt32" | "getInt8" | "getUint16" | "getUint32" | "getUint8"
            | "setBigInt64" | "setBigUint64" | "setFloat16" | "setFloat32" | "setFloat64"
            | "setInt16" | "setInt32" | "setInt8" | "setUint16" | "setUint32" | "setUint8"
        ),
        "Date" => is_object_prototype_property(property) || matches!(property,
            "getDate" | "getDay" | "getFullYear" | "getHours" | "getMilliseconds" | "getMinutes"
            | "getMonth" | "getSeconds" | "getTime" | "getTimezoneOffset" | "getUTCDate"
            | "getUTCDay" | "getUTCFullYear" | "getUTCHours" | "getUTCMilliseconds"
            | "getUTCMinutes" | "getUTCMonth" | "getUTCSeconds" | "getYear" | "setDate"
            | "setFullYear" | "setHours" | "setMilliseconds" | "setMinutes" | "setMonth"
            | "setSeconds" | "setTime" | "setUTCDate" | "setUTCFullYear" | "setUTCHours"
            | "setUTCMilliseconds" | "setUTCMinutes" | "setUTCMonth" | "setUTCSeconds"
            | "setYear" | "toDateString" | "toGMTString" | "toISOString" | "toJSON"
            | "toLocaleDateString" | "toLocaleTimeString" | "toTemporalInstant"
            | "toTimeString" | "toUTCString"
        ),
        // Excludes `size` (throws `TypeError` on `Map.prototype`).
        "Map" => is_object_prototype_property(property) || matches!(property,
            "clear" | "delete" | "entries" | "forEach" | "get" | "getOrInsert"
            | "getOrInsertComputed" | "has" | "keys" | "set" | "values"
        ),
        "Number" => is_number_prototype_property(property),
        "Promise" => is_object_prototype_property(property) || matches!(property,
            "catch" | "finally" | "then"
        ),
        // Excludes prototype getters (`dotAll`, `flags`, `global`, `source`, etc.).
        "RegExp" => is_object_prototype_property(property) || matches!(property,
            "compile" | "exec" | "test"
        ),
        // Excludes `size` (throws `TypeError` on `Set.prototype`).
        "Set" => is_object_prototype_property(property) || matches!(property,
            "add" | "clear" | "delete" | "difference" | "entries" | "forEach" | "has"
            | "intersection" | "isDisjointFrom" | "isSubsetOf" | "isSupersetOf" | "keys"
            | "symmetricDifference" | "union" | "values"
        ),
        "String" => is_string_prototype_property(property),
        // Excludes URL prototype getters (`href`, `origin`, etc.), which throw `TypeError`.
        "URL" => is_object_prototype_property(property) || property == "toJSON",
        // Excludes `size` (throws `TypeError` on `URLSearchParams.prototype`).
        "URLSearchParams" => is_object_prototype_property(property) || matches!(property,
            "append" | "delete" | "entries" | "forEach" | "get" | "getAll" | "has" | "keys"
            | "set" | "sort" | "values"
        ),
        "WeakMap" => is_object_prototype_property(property) || matches!(property,
            "delete" | "get" | "getOrInsert" | "getOrInsertComputed" | "has" | "set"
        ),
        "WeakSet" => is_object_prototype_property(property) || matches!(property,
            "add" | "delete" | "has"
        ),
        // Excludes `stack` (non-standard, engine-dependent accessor).
        global if is_error_constructor(global) || global == "AggregateError" => {
            is_object_prototype_property(property) || matches!(property, "message" | "name")
        }
        // Excludes `buffer`, `byteLength`, `byteOffset`, `length` (throw `TypeError`).
        global if is_typed_array_constructor(global) => {
            is_object_prototype_property(property)
                || matches!(property,
                    "BYTES_PER_ELEMENT" | "at" | "copyWithin" | "entries" | "every" | "fill"
                    | "filter" | "find" | "findIndex" | "findLast" | "findLastIndex" | "forEach"
                    | "includes" | "indexOf" | "join" | "keys" | "lastIndexOf" | "map" | "reduce"
                    | "reduceRight" | "reverse" | "set" | "slice" | "some" | "sort" | "subarray"
                    | "toReversed" | "toSorted" | "values" | "with"
                )
                || (global == "Uint8Array"
                    && matches!(property, "setFromBase64" | "setFromHex" | "toBase64" | "toHex"))
        }
        _ => false,
    }
}

#[cfg(test)]
mod test {
    use super::{
        KNOWN_GLOBAL_IDENTIFIERS, is_known_global_identifier, is_known_global_property,
        is_known_global_property_deep,
    };

    #[test]
    fn known_global_identifiers_table_is_sorted_and_unique() {
        // `binary_search` relies on byte-order sorting and duplicates are pointless.
        for pair in KNOWN_GLOBAL_IDENTIFIERS.windows(2) {
            assert!(pair[0] < pair[1], "`{}` must sort before `{}`", pair[0], pair[1]);
        }
    }

    #[test]
    fn known_global_identifiers_lookup() {
        assert!(is_known_global_identifier("Array"));
        assert!(is_known_global_identifier("window"));
        assert!(is_known_global_identifier("AbortController"));
        assert!(is_known_global_identifier("webkitURL"));
        assert!(!is_known_global_identifier("NaN"));
        assert!(!is_known_global_identifier("foo"));
        assert!(!is_known_global_identifier(""));
    }

    #[test]
    fn deep_prototype_globals_are_known_and_expose_prototype() {
        let prototype_globals = [
            "AggregateError",
            "Array",
            "ArrayBuffer",
            "BigInt",
            "BigInt64Array",
            "BigUint64Array",
            "Boolean",
            "DataView",
            "Date",
            "Error",
            "EvalError",
            "Float32Array",
            "Float64Array",
            "Function",
            "Int16Array",
            "Int32Array",
            "Int8Array",
            "Map",
            "Number",
            "Object",
            "Promise",
            "RangeError",
            "ReferenceError",
            "RegExp",
            "Set",
            "String",
            "Symbol",
            "SyntaxError",
            "TypeError",
            "URIError",
            "URL",
            "URLSearchParams",
            "Uint16Array",
            "Uint32Array",
            "Uint8Array",
            "Uint8ClampedArray",
            "WeakMap",
            "WeakSet",
        ];
        for global in prototype_globals {
            assert!(
                is_known_global_identifier(global),
                "`{global}` must be in KNOWN_GLOBAL_IDENTIFIERS"
            );
            assert!(
                is_known_global_property(global, "prototype"),
                "`{global}.prototype` must be recognized in is_known_global_property"
            );
            assert!(
                is_known_global_property_deep(global, "prototype", "toString"),
                "`{global}.prototype.toString` must be recognized in is_known_global_property_deep"
            );
        }
    }
}
