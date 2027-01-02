use rustc_hash::FxHashSet;
use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        AssignmentOperator, AssignmentTarget, AssignmentTargetMaybeDefault,
        AssignmentTargetProperty, BindingPattern, ExportFromDeclaration, Expression,
        ImportDeclaration, ImportDeclarationSpecifier, ObjectAssignmentTarget, PropertyKey,
        Statement,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{NodeId, SymbolId};
use oxc_span::{GetSpan, Span};
use oxc_str::{CompactStr, JSStr};

use crate::{
    config::GlobalValue,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

#[derive(Debug, Default, Clone, Deserialize)]
pub struct NoDeprecatedApi(Box<NoDeprecatedApiConfig>);

#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct NoDeprecatedApiConfig {
    /// Node.js version range (e.g. `">=16.0.0"`) used to filter suggested replacements.
    version: Option<CompactStr>,
    /// Deprecated module APIs to ignore (e.g. `["url.parse", "buffer.Buffer()", "domain"]`).
    ignore_module_items: FxHashSet<CompactStr>,
    /// Deprecated global APIs to ignore (e.g. `["Buffer()", "new Buffer()", "GLOBAL"]`).
    ignore_global_items: FxHashSet<CompactStr>,
    /// Deprecated no-op option kept for compatibility with `eslint-plugin-n`.
    ignore_indirect_dependencies: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow deprecated Node.js APIs.
    ///
    /// ### Why is this bad?
    ///
    /// Node.js marks legacy modules, methods, properties, and globals as deprecated when safer or
    /// more standard replacements exist. Deprecated APIs may emit runtime warnings or be removed in
    /// future Node.js releases.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// import domain from "node:domain";
    /// import util from "node:util";
    ///
    /// util.isArray([]);
    /// const buf = new Buffer("hello");
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// Array.isArray([]);
    /// const buf = Buffer.from("hello");
    /// ```
    NoDeprecatedApi,
    node,
    pedantic,
    config = NoDeprecatedApiConfig,
    version = "next",
    short_description = "Disallow deprecated Node.js APIs.",
);

#[derive(Clone, Copy)]
enum ReportKind {
    Read,
    Call,
    Construct,
}

#[derive(Clone, Copy)]
enum ReplacedBy {
    None,
    Static(&'static str),
    Candidates(&'static [(&'static str, (u32, u32, u32))]),
}

#[derive(Clone, Copy)]
struct DeprecatedInfo {
    since: &'static str,
    removed: Option<&'static str>,
    replaced_by: ReplacedBy,
}

impl DeprecatedInfo {
    const fn simple(since: &'static str) -> Self {
        Self { since, removed: None, replaced_by: ReplacedBy::None }
    }

    const fn with_static(since: &'static str, replaced_by: &'static str) -> Self {
        Self { since, removed: None, replaced_by: ReplacedBy::Static(replaced_by) }
    }

    const fn with_candidates(
        since: &'static str,
        candidates: &'static [(&'static str, (u32, u32, u32))],
    ) -> Self {
        Self { since, removed: None, replaced_by: ReplacedBy::Candidates(candidates) }
    }

    const fn removed(since: &'static str, removed: &'static str) -> Self {
        Self { since, removed: Some(removed), replaced_by: ReplacedBy::None }
    }
}

#[derive(Clone, Copy)]
enum SpecialKind {
    None,
    Require,
    ProcessGetBuiltinModule,
    GlobalRoot,
}

struct TraceNode {
    read: Option<DeprecatedInfo>,
    call: Option<DeprecatedInfo>,
    construct: Option<DeprecatedInfo>,
    special: SpecialKind,
    properties: &'static [(&'static str, &'static TraceNode)],
}

impl TraceNode {
    const fn leaf_read(info: DeprecatedInfo) -> Self {
        Self {
            read: Some(info),
            call: None,
            construct: None,
            special: SpecialKind::None,
            properties: &[],
        }
    }

    const fn leaf_call(info: DeprecatedInfo) -> Self {
        Self {
            read: None,
            call: Some(info),
            construct: None,
            special: SpecialKind::None,
            properties: &[],
        }
    }

    const fn container(properties: &'static [(&'static str, &'static TraceNode)]) -> Self {
        Self { read: None, call: None, construct: None, special: SpecialKind::None, properties }
    }

    fn child(&self, name: &str) -> Option<(&'static str, &'static TraceNode)> {
        if matches!(self.special, SpecialKind::GlobalRoot) {
            lookup_global(name)
        } else {
            self.properties.iter().find(|(k, _)| *k == name).copied()
        }
    }
}

static LINKLIST_MOD: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("5.0.0"));
static STREAM_WRAP_MOD: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("12.0.0"));

static ASYNC_HOOKS_CURRENT_ID: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "8.2.0",
    &[("'async_hooks.executionAsyncId()'", (8, 1, 0))],
));
static ASYNC_HOOKS_TRIGGER_ID: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("8.2.0", "'async_hooks.triggerAsyncId()'"));
static ASYNC_HOOKS_MOD: TraceNode = TraceNode::container(&[
    ("currentId", &ASYNC_HOOKS_CURRENT_ID),
    ("triggerId", &ASYNC_HOOKS_TRIGGER_ID),
]);

static BUFFER_REPLACEMENTS: &[(&str, (u32, u32, u32))] =
    &[("'buffer.Buffer.alloc()'", (5, 10, 0)), ("'buffer.Buffer.from()'", (5, 10, 0))];
static BUFFER_CTOR: TraceNode = TraceNode {
    read: None,
    call: Some(DeprecatedInfo::with_candidates("6.0.0", BUFFER_REPLACEMENTS)),
    construct: Some(DeprecatedInfo::with_candidates("6.0.0", BUFFER_REPLACEMENTS)),
    special: SpecialKind::None,
    properties: &[],
};
static BUFFER_SLOW_BUFFER: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "6.0.0",
    &[("'buffer.Buffer.allocUnsafeSlow()'", (5, 12, 0))],
));
static BUFFER_MOD: TraceNode =
    TraceNode::container(&[("Buffer", &BUFFER_CTOR), ("SlowBuffer", &BUFFER_SLOW_BUFFER)]);

static CONSTANTS_MOD: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_static(
    "6.3.0",
    "'constants' property of each module",
));

static CRYPTO_TO_BUF: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("11.0.0"));
static CRYPTO_CREDENTIALS: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("0.12.0", "'tls.SecureContext'"));
static CRYPTO_DEFAULT_ENCODING: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("10.0.0"));
static CRYPTO_CREATE_CIPHER: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "10.0.0",
    &[("'crypto.createCipheriv()'", (0, 1, 94))],
));
static CRYPTO_CREATE_CREDENTIALS: TraceNode = TraceNode::leaf_read(
    DeprecatedInfo::with_candidates("0.12.0", &[("'tls.createSecureContext()'", (0, 11, 13))]),
);
static CRYPTO_CREATE_DECIPHER: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "10.0.0",
    &[("'crypto.createDecipheriv()'", (0, 1, 94))],
));
static CRYPTO_FIPS: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "10.0.0",
    &[("'crypto.getFips()' and 'crypto.setFips()'", (10, 0, 0))],
));
static CRYPTO_RANDOM_BYTES_REPL: &[(&str, (u32, u32, u32))] =
    &[("'crypto.randomBytes()'", (0, 5, 8))];
static CRYPTO_PRNG: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_candidates("11.0.0", CRYPTO_RANDOM_BYTES_REPL));
static CRYPTO_MOD: TraceNode = TraceNode::container(&[
    ("_toBuf", &CRYPTO_TO_BUF),
    ("Credentials", &CRYPTO_CREDENTIALS),
    ("DEFAULT_ENCODING", &CRYPTO_DEFAULT_ENCODING),
    ("createCipher", &CRYPTO_CREATE_CIPHER),
    ("createCredentials", &CRYPTO_CREATE_CREDENTIALS),
    ("createDecipher", &CRYPTO_CREATE_DECIPHER),
    ("fips", &CRYPTO_FIPS),
    ("prng", &CRYPTO_PRNG),
    ("pseudoRandomBytes", &CRYPTO_PRNG),
    ("rng", &CRYPTO_PRNG),
]);

static DOMAIN_MOD: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("4.0.0"));

static EVENTS_LISTENER_COUNT: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "4.0.0",
    &[("'events.EventEmitter#listenerCount()'", (3, 2, 0))],
));
static EVENTS_EMITTER: TraceNode =
    TraceNode::container(&[("listenerCount", &EVENTS_LISTENER_COUNT)]);
static EVENTS_MOD: TraceNode = TraceNode::container(&[
    ("EventEmitter", &EVENTS_EMITTER),
    ("listenerCount", &EVENTS_LISTENER_COUNT),
]);

static FREELIST_MOD: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("4.0.0"));

static FS_SYNC_WRITE_STREAM: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("4.0.0"));
static FS_EXISTS: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "4.0.0",
    &[("'fs.stat()'", (0, 0, 2)), ("'fs.access()'", (0, 11, 15))],
));
static FS_LCHMOD: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("0.4.0"));
static FS_MOD: TraceNode = TraceNode::container(&[
    ("SyncWriteStream", &FS_SYNC_WRITE_STREAM),
    ("exists", &FS_EXISTS),
    ("lchmod", &FS_LCHMOD),
    ("lchmodSync", &FS_LCHMOD),
]);

static HTTP_CREATE_CLIENT: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "0.10.0",
    &[("'http.request()'", (0, 3, 6))],
));
static HTTP_MOD: TraceNode = TraceNode::container(&[("createClient", &HTTP_CREATE_CLIENT)]);

static MODULE_CREATE_REQUIRE_FROM_PATH: TraceNode = TraceNode::leaf_read(
    DeprecatedInfo::with_candidates("12.2.0", &[("'module.createRequire()'", (12, 2, 0))]),
);
static MODULE_REQUIRE_REPL: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("6.0.0", "'require(\"repl\")'"));
static MODULE_DEBUG: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("9.0.0"));
static MODULE_INNER: TraceNode = TraceNode::container(&[
    ("createRequireFromPath", &MODULE_CREATE_REQUIRE_FROM_PATH),
    ("requireRepl", &MODULE_REQUIRE_REPL),
    ("_debug", &MODULE_DEBUG),
]);
static MODULE_MOD: TraceNode = TraceNode::container(&[
    ("Module", &MODULE_INNER),
    ("createRequireFromPath", &MODULE_CREATE_REQUIRE_FROM_PATH),
    ("requireRepl", &MODULE_REQUIRE_REPL),
    ("_debug", &MODULE_DEBUG),
]);

static NET_SET_SIMULTANEOUS_ACCEPTS: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::simple("12.0.0"));
static NET_MOD: TraceNode =
    TraceNode::container(&[("_setSimultaneousAccepts", &NET_SET_SIMULTANEOUS_ACCEPTS)]);

static OS_GET_NETWORK_INTERFACES: TraceNode = TraceNode::leaf_read(
    DeprecatedInfo::with_candidates("0.6.0", &[("'os.networkInterfaces()'", (0, 6, 0))]),
);
static OS_TMP_DIR: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_candidates("7.0.0", &[("'os.tmpdir()'", (0, 9, 9))]));
static OS_MOD: TraceNode = TraceNode::container(&[
    ("getNetworkInterfaces", &OS_GET_NETWORK_INTERFACES),
    ("tmpDir", &OS_TMP_DIR),
]);

static PATH_MAKE_LONG: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "9.0.0",
    &[("'path.toNamespacedPath()'", (9, 0, 0))],
));
static PATH_MOD: TraceNode = TraceNode::container(&[("_makeLong", &PATH_MAKE_LONG)]);

static PROCESS_EVENT_EMITTER: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("0.6.0", "'require(\"events\")'"));
static PROCESS_ASSERT: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("10.0.0", "'require(\"assert\")'"));
static PROCESS_BINDING: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("10.9.0"));
static PROCESS_ENV_REPL_HISTORY: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("4.0.0", "'NODE_REPL_HISTORY'"));
static PROCESS_ENV: TraceNode =
    TraceNode::container(&[("NODE_REPL_HISTORY_FILE", &PROCESS_ENV_REPL_HISTORY)]);
static PROCESS_REPORT_TRIGGER: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("11.12.0", "'process.report.writeReport()'"));
static PROCESS_REPORT: TraceNode =
    TraceNode::container(&[("triggerReport", &PROCESS_REPORT_TRIGGER)]);
static PROCESS_GET_BUILTIN_MODULE: TraceNode = TraceNode {
    read: None,
    call: None,
    construct: None,
    special: SpecialKind::ProcessGetBuiltinModule,
    properties: &[],
};
static PROCESS_MOD: TraceNode = TraceNode::container(&[
    ("EventEmitter", &PROCESS_EVENT_EMITTER),
    ("assert", &PROCESS_ASSERT),
    ("binding", &PROCESS_BINDING),
    ("env", &PROCESS_ENV),
    ("report", &PROCESS_REPORT),
]);
static PROCESS_GLOBAL: TraceNode = TraceNode::container(&[
    ("EventEmitter", &PROCESS_EVENT_EMITTER),
    ("assert", &PROCESS_ASSERT),
    ("binding", &PROCESS_BINDING),
    ("env", &PROCESS_ENV),
    ("report", &PROCESS_REPORT),
    ("getBuiltinModule", &PROCESS_GET_BUILTIN_MODULE),
]);

static PUNYCODE_MOD: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_static(
    "7.0.0",
    "'https://www.npmjs.com/package/punycode'",
));

static READLINE_CODE_POINT_AT: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("4.0.0"));
static READLINE_V6: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("6.0.0"));
static READLINE_MOD: TraceNode = TraceNode::container(&[
    ("codePointAt", &READLINE_CODE_POINT_AT),
    ("getStringWidth", &READLINE_V6),
    ("isFullWidthCodePoint", &READLINE_V6),
    ("stripVTControlCharacters", &READLINE_V6),
]);

static REPL_SERVER: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("22.9.0", "new repl.REPLServer()"));
static REPL_RECOVERABLE: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("22.9.0", "new repl.Recoverable()"));
static REPL_MODE_MAGIC: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("8.0.0"));
static REPL_BUILTIN_MODULES: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("22.16.0", "module.builtinModules"));
static REPL_MOD: TraceNode = TraceNode::container(&[
    ("REPLServer", &REPL_SERVER),
    ("Recoverable", &REPL_RECOVERABLE),
    ("REPL_MODE_MAGIC", &REPL_MODE_MAGIC),
    ("builtinModules", &REPL_BUILTIN_MODULES),
]);

static SYS_MOD: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("0.3.0", "'util' module"));

static TIMERS_ENROLL: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "10.0.0",
    &[("'setTimeout()'", (0, 0, 1)), ("'setInterval()'", (0, 0, 1))],
));
static TIMERS_UNENROLL: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "10.0.0",
    &[("'clearTimeout()'", (0, 0, 1)), ("'clearInterval()'", (0, 0, 1))],
));
static TIMERS_MOD: TraceNode =
    TraceNode::container(&[("enroll", &TIMERS_ENROLL), ("unenroll", &TIMERS_UNENROLL)]);

static TLS_CLEARTEXT_STREAM: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("0.10.0"));
static TLS_CRYPTO_STREAM: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "0.12.0",
    &[("'tls.TLSSocket'", (0, 11, 4))],
));
static TLS_SECURE_PAIR: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "6.0.0",
    &[("'tls.TLSSocket'", (0, 11, 4))],
));
static TLS_CONVERT_NPN: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("10.0.0"));
static TLS_PARSE_CERT_STRING: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "8.6.0",
    &[("'querystring.parse()'", (0, 1, 25))],
));
static TLS_MOD: TraceNode = TraceNode::container(&[
    ("CleartextStream", &TLS_CLEARTEXT_STREAM),
    ("CryptoStream", &TLS_CRYPTO_STREAM),
    ("SecurePair", &TLS_SECURE_PAIR),
    ("convertNPNProtocols", &TLS_CONVERT_NPN),
    ("createSecurePair", &TLS_SECURE_PAIR),
    ("parseCertString", &TLS_PARSE_CERT_STRING),
]);

static TTY_SET_RAW_MODE: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_static(
    "0.10.0",
    "'tty.ReadStream#setRawMode()' (e.g. 'process.stdin.setRawMode()')",
));
static TTY_MOD: TraceNode = TraceNode::container(&[("setRawMode", &TTY_SET_RAW_MODE)]);

static URL_PARSE_OR_RESOLVE: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "11.0.0",
    &[("'url.URL' constructor", (6, 13, 0))],
));
static URL_MOD: TraceNode =
    TraceNode::container(&[("parse", &URL_PARSE_OR_RESOLVE), ("resolve", &URL_PARSE_OR_RESOLVE)]);

static UTIL_CONSOLE_ERROR: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "0.12.0",
    &[("'console.error()'", (0, 1, 100))],
));
static UTIL_CONSOLE_LOG: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "0.12.0",
    &[("'console.log()'", (0, 1, 100))],
));
static UTIL_IS_ARRAY: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "4.0.0",
    &[("'Array.isArray()'", (0, 1, 100))],
));
static UTIL_IS_BUFFER: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "4.0.0",
    &[("'Buffer.isBuffer()'", (0, 1, 101))],
));
static UTIL_V4: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("4.0.0"));
static UTIL_LOG: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("6.0.0", "a third party module"));
static UTIL_PUMP: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "0.10.0",
    &[("'stream.Readable#pipe()'", (0, 9, 4))],
));
static UTIL_EXTEND: TraceNode = TraceNode::leaf_read(DeprecatedInfo::with_candidates(
    "6.0.0",
    &[("'Object.assign()'", (4, 0, 0))],
));
static UTIL_MOD: TraceNode = TraceNode::container(&[
    ("debug", &UTIL_CONSOLE_ERROR),
    ("error", &UTIL_CONSOLE_ERROR),
    ("isArray", &UTIL_IS_ARRAY),
    ("isBoolean", &UTIL_V4),
    ("isBuffer", &UTIL_IS_BUFFER),
    ("isDate", &UTIL_V4),
    ("isError", &UTIL_V4),
    ("isFunction", &UTIL_V4),
    ("isNull", &UTIL_V4),
    ("isNullOrUndefined", &UTIL_V4),
    ("isNumber", &UTIL_V4),
    ("isObject", &UTIL_V4),
    ("isPrimitive", &UTIL_V4),
    ("isRegExp", &UTIL_V4),
    ("isString", &UTIL_V4),
    ("isSymbol", &UTIL_V4),
    ("isUndefined", &UTIL_V4),
    ("log", &UTIL_LOG),
    ("print", &UTIL_CONSOLE_LOG),
    ("pump", &UTIL_PUMP),
    ("puts", &UTIL_CONSOLE_LOG),
    ("_extend", &UTIL_EXTEND),
]);

static VM_RUN_IN_DEBUG_CONTEXT: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("8.0.0"));
static VM_MOD: TraceNode = TraceNode::container(&[("runInDebugContext", &VM_RUN_IN_DEBUG_CONTEXT)]);

static ZLIB_BROTLI_COMPRESS: TraceNode =
    TraceNode::leaf_call(DeprecatedInfo::with_static("22.9.0", "new zlib.BrotliCompress()"));
static ZLIB_BROTLI_DECOMPRESS: TraceNode =
    TraceNode::leaf_call(DeprecatedInfo::with_static("22.9.0", "new zlib.BrotliDecompress()"));
static ZLIB_DEFLATE: TraceNode =
    TraceNode::leaf_call(DeprecatedInfo::with_static("22.9.0", "new zlib.Deflate()"));
static ZLIB_DEFLATE_RAW: TraceNode =
    TraceNode::leaf_call(DeprecatedInfo::with_static("22.9.0", "new zlib.DeflateRaw()"));
static ZLIB_GUNZIP: TraceNode =
    TraceNode::leaf_call(DeprecatedInfo::with_static("22.9.0", "new zlib.Gunzip()"));
static ZLIB_GZIP: TraceNode =
    TraceNode::leaf_call(DeprecatedInfo::with_static("22.9.0", "new zlib.Gzip()"));
static ZLIB_INFLATE: TraceNode =
    TraceNode::leaf_call(DeprecatedInfo::with_static("22.9.0", "new zlib.Inflate()"));
static ZLIB_INFLATE_RAW: TraceNode =
    TraceNode::leaf_call(DeprecatedInfo::with_static("22.9.0", "new zlib.InflateRaw()"));
static ZLIB_UNZIP: TraceNode =
    TraceNode::leaf_call(DeprecatedInfo::with_static("22.9.0", "new zlib.Unzip()"));
static ZLIB_MOD: TraceNode = TraceNode::container(&[
    ("BrotliCompress", &ZLIB_BROTLI_COMPRESS),
    ("BrotliDecompress", &ZLIB_BROTLI_DECOMPRESS),
    ("Deflate", &ZLIB_DEFLATE),
    ("DeflateRaw", &ZLIB_DEFLATE_RAW),
    ("Gunzip", &ZLIB_GUNZIP),
    ("Gzip", &ZLIB_GZIP),
    ("Inflate", &ZLIB_INFLATE),
    ("InflateRaw", &ZLIB_INFLATE_RAW),
    ("Unzip", &ZLIB_UNZIP),
]);

static GLOBAL_BUFFER_REPLACEMENTS: &[(&str, (u32, u32, u32))] =
    &[("'Buffer.alloc()'", (5, 10, 0)), ("'Buffer.from()'", (5, 10, 0))];
static GLOBAL_BUFFER: TraceNode = TraceNode {
    read: None,
    call: Some(DeprecatedInfo::with_candidates("6.0.0", GLOBAL_BUFFER_REPLACEMENTS)),
    construct: Some(DeprecatedInfo::with_candidates("6.0.0", GLOBAL_BUFFER_REPLACEMENTS)),
    special: SpecialKind::None,
    properties: &[],
};
static GLOBAL_COUNTER: TraceNode = TraceNode::leaf_read(DeprecatedInfo::simple("11.0.0"));
static GLOBAL_ALIAS: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_candidates("6.0.0", &[("'global'", (0, 1, 27))]));
static GLOBAL_INTL_V8_BREAK_ITERATOR: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::removed("7.0.0", "9.0.0"));
static GLOBAL_INTL: TraceNode =
    TraceNode::container(&[("v8BreakIterator", &GLOBAL_INTL_V8_BREAK_ITERATOR)]);
static GLOBAL_REQUIRE_EXTENSIONS: TraceNode =
    TraceNode::leaf_read(DeprecatedInfo::with_static("0.12.0", "compiling them ahead of time"));
static GLOBAL_REQUIRE: TraceNode = TraceNode {
    read: None,
    call: None,
    construct: None,
    special: SpecialKind::Require,
    properties: &[("extensions", &GLOBAL_REQUIRE_EXTENSIONS)],
};
static GLOBAL_ROOT_PROXY: TraceNode = TraceNode {
    read: None,
    call: None,
    construct: None,
    special: SpecialKind::GlobalRoot,
    properties: &[],
};

struct GlobalEntry {
    name: &'static str,
    node: &'static TraceNode,
    /// Only track as a bare global when configured in `globals` (avoids false positives on DOM/browser names like `root`).
    requires_explicit: bool,
}

static GLOBAL_ENTRIES: &[GlobalEntry] = &[
    GlobalEntry { name: "Buffer", node: &GLOBAL_BUFFER, requires_explicit: false },
    GlobalEntry {
        name: "COUNTER_NET_SERVER_CONNECTION",
        node: &GLOBAL_COUNTER,
        requires_explicit: true,
    },
    GlobalEntry {
        name: "COUNTER_NET_SERVER_CONNECTION_CLOSE",
        node: &GLOBAL_COUNTER,
        requires_explicit: true,
    },
    GlobalEntry {
        name: "COUNTER_HTTP_SERVER_REQUEST",
        node: &GLOBAL_COUNTER,
        requires_explicit: true,
    },
    GlobalEntry {
        name: "COUNTER_HTTP_SERVER_RESPONSE",
        node: &GLOBAL_COUNTER,
        requires_explicit: true,
    },
    GlobalEntry {
        name: "COUNTER_HTTP_CLIENT_REQUEST",
        node: &GLOBAL_COUNTER,
        requires_explicit: true,
    },
    GlobalEntry {
        name: "COUNTER_HTTP_CLIENT_RESPONSE",
        node: &GLOBAL_COUNTER,
        requires_explicit: true,
    },
    GlobalEntry { name: "GLOBAL", node: &GLOBAL_ALIAS, requires_explicit: true },
    GlobalEntry { name: "Intl", node: &GLOBAL_INTL, requires_explicit: false },
    GlobalEntry { name: "require", node: &GLOBAL_REQUIRE, requires_explicit: false },
    GlobalEntry { name: "root", node: &GLOBAL_ALIAS, requires_explicit: true },
    GlobalEntry { name: "process", node: &PROCESS_GLOBAL, requires_explicit: false },
    GlobalEntry { name: "global", node: &GLOBAL_ROOT_PROXY, requires_explicit: false },
    GlobalEntry { name: "globalThis", node: &GLOBAL_ROOT_PROXY, requires_explicit: false },
];

fn lookup_module(specifier: &str) -> Option<(&'static str, &'static TraceNode)> {
    if specifier == "safe-buffer" {
        return Some(("safe-buffer", &BUFFER_MOD));
    }
    let bare = specifier.strip_prefix("node:").unwrap_or(specifier);
    match bare {
        "_linklist" => Some(("_linklist", &LINKLIST_MOD)),
        "_stream_wrap" => Some(("_stream_wrap", &STREAM_WRAP_MOD)),
        "async_hooks" => Some(("async_hooks", &ASYNC_HOOKS_MOD)),
        "buffer" => Some(("buffer", &BUFFER_MOD)),
        "constants" => Some(("constants", &CONSTANTS_MOD)),
        "crypto" => Some(("crypto", &CRYPTO_MOD)),
        "domain" => Some(("domain", &DOMAIN_MOD)),
        "events" => Some(("events", &EVENTS_MOD)),
        "freelist" => Some(("freelist", &FREELIST_MOD)),
        "fs" => Some(("fs", &FS_MOD)),
        "http" => Some(("http", &HTTP_MOD)),
        "module" => Some(("module", &MODULE_MOD)),
        "net" => Some(("net", &NET_MOD)),
        "os" => Some(("os", &OS_MOD)),
        "path" => Some(("path", &PATH_MOD)),
        "process" => Some(("process", &PROCESS_MOD)),
        "punycode" => Some(("punycode", &PUNYCODE_MOD)),
        "readline" => Some(("readline", &READLINE_MOD)),
        "repl" => Some(("repl", &REPL_MOD)),
        "sys" => Some(("sys", &SYS_MOD)),
        "timers" => Some(("timers", &TIMERS_MOD)),
        "tls" => Some(("tls", &TLS_MOD)),
        "tty" => Some(("tty", &TTY_MOD)),
        "url" => Some(("url", &URL_MOD)),
        "util" => Some(("util", &UTIL_MOD)),
        "vm" => Some(("vm", &VM_MOD)),
        "zlib" => Some(("zlib", &ZLIB_MOD)),
        _ => None,
    }
}

fn lookup_global(name: &str) -> Option<(&'static str, &'static TraceNode)> {
    GLOBAL_ENTRIES.iter().find(|e| e.name == name).map(|e| (e.name, e.node))
}

fn parse_version_part(s: &str) -> Option<u32> {
    let digits_end = s.bytes().take_while(u8::is_ascii_digit).count();
    if digits_end == 0 {
        return None;
    }
    s[..digits_end].parse::<u32>().ok()
}

fn parse_semver_tuple(s: &str) -> Option<((u32, u32, u32), usize)> {
    let trimmed = s.trim().trim_start_matches(['v', 'V']);
    if matches!(trimmed, "*" | "x" | "X") {
        return Some(((0, 0, 0), 0));
    }
    let mut parts = trimmed.split('.');
    let major = parse_version_part(parts.next()?)?;
    let minor = parts.next().and_then(parse_version_part);
    let patch = parts.next().and_then(parse_version_part);
    let count = 1 + usize::from(minor.is_some()) + usize::from(patch.is_some());
    Some(((major, minor.unwrap_or(0), patch.unwrap_or(0)), count))
}

fn parse_gt_lower_bound(s: &str) -> Option<(u32, u32, u32)> {
    let ((major, minor, patch), count) = parse_semver_tuple(s)?;
    Some(match count {
        0 => (0, 0, 0),
        1 => (major.saturating_add(1), 0, 0),
        2 => (major, minor.saturating_add(1), 0),
        _ => (major, minor, patch.saturating_add(1)),
    })
}

fn parse_comparator_lower_bound(comp: &str) -> Option<(u32, u32, u32)> {
    if comp.starts_with('<') {
        return Some((0, 0, 0));
    }
    if let Some(rest) = comp.strip_prefix(">=") {
        return parse_semver_tuple(rest).map(|(v, _)| v);
    }
    if let Some(rest) = comp.strip_prefix('>') {
        return parse_gt_lower_bound(rest);
    }
    parse_semver_tuple(comp.trim_start_matches(['^', '~', '='])).map(|(v, _)| v)
}

fn parse_min_semver(range: &str) -> Option<(u32, u32, u32)> {
    let mut overall_min: Option<(u32, u32, u32)> = None;

    for set in range.split("||") {
        let set = set.trim();
        if set.is_empty() {
            continue;
        }
        let set_min = if let Some((left, _)) = set.split_once(" - ") {
            parse_semver_tuple(left).map(|(v, _)| v)
        } else {
            let mut max_lower: Option<(u32, u32, u32)> = None;
            let mut tokens = set.split_whitespace();
            while let Some(tok) = tokens.next() {
                let lower = if matches!(tok, ">=" | ">" | "<=" | "<" | "=" | "^" | "~") {
                    let next = tokens.next()?;
                    if tok.starts_with('<') {
                        Some((0, 0, 0))
                    } else if tok == ">" {
                        parse_gt_lower_bound(next)
                    } else {
                        parse_semver_tuple(next).map(|(v, _)| v)
                    }
                } else {
                    parse_comparator_lower_bound(tok)
                }?;
                max_lower = Some(max_lower.map_or(lower, |cur| cur.max(lower)));
            }
            max_lower
        }?;

        overall_min = Some(overall_min.map_or(set_min, |cur| cur.min(set_min)));
    }

    overall_min
}

fn format_replace_message(replaced_by: ReplacedBy, min_version: Option<(u32, u32, u32)>) -> String {
    match replaced_by {
        ReplacedBy::None => String::new(),
        ReplacedBy::Static(s) => format!(". Use {s} instead"),
        ReplacedBy::Candidates(candidates) => {
            let names: Vec<&str> = candidates
                .iter()
                .filter(|(_, supported)| min_version.is_none_or(|min_v| min_v >= *supported))
                .map(|(name, _)| *name)
                .collect();
            if names.is_empty() {
                String::new()
            } else {
                format!(". Use {} instead", names.join(" or "))
            }
        }
    }
}

fn format_item_name(kind: ReportKind, path: &[&str]) -> String {
    let base = path.join(".");
    match kind {
        ReportKind::Read => base,
        ReportKind::Call => format!("{base}()"),
        ReportKind::Construct => format!("new {base}()"),
    }
}

fn static_string_from_expr<'a>(expr: &'a Expression<'a>) -> Option<&'a str> {
    match expr.without_parentheses() {
        Expression::StringLiteral(lit) => lit.value.as_str(),
        Expression::TemplateLiteral(tpl) => tpl.single_quasi().and_then(JSStr::as_str),
        _ => None,
    }
}

fn static_property_key_name<'a>(key: &'a PropertyKey<'a>) -> Option<&'a str> {
    match key {
        PropertyKey::StaticIdentifier(id) => Some(id.name.as_str()),
        _ => key.as_expression().and_then(static_string_from_expr),
    }
}

struct Tracker<'a, 'b> {
    ctx: &'b LintContext<'a>,
    config: &'b NoDeprecatedApiConfig,
    min_version: Option<(u32, u32, u32)>,
    visited_symbols: FxHashSet<(SymbolId, usize)>,
}

const MAX_TRACE_DEPTH: usize = 16;

impl<'a> Tracker<'a, '_> {
    fn report(
        &self,
        span: Span,
        kind: ReportKind,
        path: &[&str],
        info: DeprecatedInfo,
        is_global: bool,
    ) {
        let item_name = format_item_name(kind, path);
        if is_global {
            if self.config.ignore_global_items.contains(item_name.as_str()) {
                return;
            }
        } else if self.config.ignore_module_items.contains(item_name.as_str()) {
            return;
        }

        let suffix = if !is_global && path.len() == 1 { " module" } else { "" };
        let message = if let Some(removed) = info.removed {
            format!(
                "'{item_name}'{suffix} was deprecated since v{}, and removed in v{removed}.",
                info.since
            )
        } else {
            let replace = format_replace_message(info.replaced_by, self.min_version);
            format!("'{item_name}'{suffix} was deprecated since v{}{replace}.", info.since)
        };

        self.ctx.diagnostic(OxcDiagnostic::warn(message).with_label(span));
    }

    fn check_globals(&mut self) {
        let scoping = self.ctx.scoping();
        let unresolved = scoping.root_unresolved_references();
        let globals_cfg = self.ctx.globals();

        for entry in GLOBAL_ENTRIES {
            let Some(ref_ids) = unresolved.get(entry.name) else {
                continue;
            };
            if entry.requires_explicit {
                if !self
                    .ctx
                    .get_global_variable_value(entry.name)
                    .is_some_and(|v| v != GlobalValue::Off)
                {
                    continue;
                }
            } else if globals_cfg.get(entry.name).is_some_and(|v| *v == GlobalValue::Off) {
                continue;
            }
            if ref_ids.iter().any(|&ref_id| scoping.get_reference(ref_id).is_write()) {
                continue;
            }
            for &ref_id in ref_ids {
                let reference = scoping.get_reference(ref_id);
                if !reference.is_read() {
                    continue;
                }
                let node_id = reference.node_id();
                if let Some(info) = entry.node.read {
                    let span = self.ctx.nodes().kind(node_id).span();
                    self.report(span, ReportKind::Read, &[entry.name], info, true);
                }
                let mut path = Vec::with_capacity(4);
                if !matches!(entry.node.special, SpecialKind::GlobalRoot) {
                    path.push(entry.name);
                }
                self.trace_expression(node_id, entry.node, &mut path, true, 0);
            }
        }
    }

    fn check_esm(&mut self) {
        let module_record = self.ctx.module_record();
        if !module_record.has_module_syntax {
            return;
        }

        let has_matching_module = module_record
            .requested_modules
            .keys()
            .any(|spec| lookup_module(spec.as_str()).is_some());
        if !has_matching_module {
            return;
        }

        let program = self.ctx.nodes().program();
        for stmt in &program.body {
            match stmt {
                Statement::ImportDeclaration(import_decl) => self.check_import_decl(import_decl),
                Statement::ExportFromDeclaration(export_decl) => {
                    self.check_export_from_decl(export_decl);
                }
                Statement::ExportAllDeclaration(export_all) => {
                    if export_all.export_kind.is_type() {
                        continue;
                    }
                    if let Some(source) = export_all.source.value.as_str()
                        && let Some((canonical, mod_node)) = lookup_module(source)
                    {
                        if let Some(info) = mod_node.read {
                            self.report(
                                export_all.span,
                                ReportKind::Read,
                                &[canonical],
                                info,
                                false,
                            );
                        }
                        for &(name, child) in mod_node.properties {
                            if let Some(info) = child.read {
                                self.report(
                                    export_all.span,
                                    ReportKind::Read,
                                    &[canonical, name],
                                    info,
                                    false,
                                );
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn check_import_decl(&mut self, import_decl: &ImportDeclaration<'a>) {
        if import_decl.import_kind.is_type() {
            return;
        }
        let Some(source) = import_decl.source.value.as_str() else {
            return;
        };
        let Some((canonical, mod_node)) = lookup_module(source) else {
            return;
        };

        if let Some(info) = mod_node.read {
            self.report(import_decl.span, ReportKind::Read, &[canonical], info, false);
        }

        let Some(specifiers) = &import_decl.specifiers else {
            return;
        };

        for specifier in specifiers {
            match specifier {
                ImportDeclarationSpecifier::ImportDefaultSpecifier(_)
                | ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => {
                    let mut path = vec![canonical];
                    self.trace_symbol(specifier.symbol_id(), mod_node, &mut path, false, 0);
                }
                ImportDeclarationSpecifier::ImportSpecifier(named_spec) => {
                    if named_spec.import_kind.is_type() {
                        continue;
                    }
                    let imported = named_spec.imported.name().as_str();
                    if imported == "default" {
                        let mut path = vec![canonical];
                        self.trace_symbol(
                            named_spec.local.symbol_id(),
                            mod_node,
                            &mut path,
                            false,
                            0,
                        );
                    } else if let Some((static_imported, child)) = mod_node.child(imported) {
                        let mut path = vec![canonical, static_imported];
                        if let Some(info) = child.read {
                            self.report(named_spec.span, ReportKind::Read, &path, info, false);
                        }
                        self.trace_symbol(named_spec.local.symbol_id(), child, &mut path, false, 0);
                    }
                }
            }
        }
    }

    fn check_export_from_decl(&self, export_decl: &ExportFromDeclaration<'a>) {
        if export_decl.export_kind.is_type() {
            return;
        }
        let Some(source) = export_decl.source.value.as_str() else {
            return;
        };
        let Some((canonical, mod_node)) = lookup_module(source) else {
            return;
        };

        if let Some(info) = mod_node.read {
            self.report(export_decl.span, ReportKind::Read, &[canonical], info, false);
        }

        for specifier in &export_decl.specifiers {
            if specifier.export_kind.is_type() {
                continue;
            }
            let local = specifier.local.name().as_str();
            if let Some((static_local, child)) = mod_node.child(local)
                && let Some(info) = child.read
            {
                self.report(
                    specifier.span,
                    ReportKind::Read,
                    &[canonical, static_local],
                    info,
                    false,
                );
            }
        }
    }

    fn trace_symbol(
        &mut self,
        symbol_id: SymbolId,
        trace_node: &'static TraceNode,
        path: &mut Vec<&'static str>,
        is_global: bool,
        depth: usize,
    ) {
        if depth >= MAX_TRACE_DEPTH
            || !self.visited_symbols.insert((symbol_id, std::ptr::from_ref(trace_node) as usize))
        {
            return;
        }

        let ref_node_ids: Vec<NodeId> = self
            .ctx
            .scoping()
            .get_resolved_references(symbol_id)
            .filter(|r| r.is_read() && !r.is_write())
            .map(oxc_semantic::Reference::node_id)
            .collect();

        for node_id in ref_node_ids {
            self.trace_expression(node_id, trace_node, path, is_global, depth + 1);
        }
    }

    fn trace_binding_pattern(
        &mut self,
        pattern: &BindingPattern<'a>,
        trace_node: &'static TraceNode,
        path: &mut Vec<&'static str>,
        is_global: bool,
        depth: usize,
    ) {
        if depth >= MAX_TRACE_DEPTH {
            return;
        }
        match pattern {
            BindingPattern::BindingIdentifier(id) => {
                self.trace_symbol(id.symbol_id(), trace_node, path, is_global, depth + 1);
            }
            BindingPattern::AssignmentPattern(assign) => {
                self.trace_binding_pattern(&assign.left, trace_node, path, is_global, depth);
            }
            BindingPattern::ObjectPattern(obj) => {
                for prop in &obj.properties {
                    let Some(prop_name) = static_property_key_name(&prop.key) else {
                        continue;
                    };
                    if let Some((static_name, child)) = trace_node.child(prop_name) {
                        let pushed = !matches!(child.special, SpecialKind::GlobalRoot);
                        if pushed {
                            path.push(static_name);
                        }
                        if let Some(info) = child.read {
                            self.report(prop.span, ReportKind::Read, path, info, is_global);
                        }
                        self.trace_binding_pattern(&prop.value, child, path, is_global, depth + 1);
                        if pushed {
                            path.pop();
                        }
                    }
                }
            }
            BindingPattern::ArrayPattern(_) => {}
        }
    }

    fn trace_assignment_target(
        &mut self,
        target: &AssignmentTarget<'a>,
        trace_node: &'static TraceNode,
        path: &mut Vec<&'static str>,
        is_global: bool,
        depth: usize,
    ) {
        if depth >= MAX_TRACE_DEPTH {
            return;
        }
        match target {
            AssignmentTarget::AssignmentTargetIdentifier(id) => {
                if let Some(sym_id) =
                    self.ctx.scoping().get_reference(id.reference_id()).symbol_id()
                {
                    self.trace_symbol(sym_id, trace_node, path, is_global, depth + 1);
                }
            }
            AssignmentTarget::ObjectAssignmentTarget(obj) => {
                self.trace_object_assignment_target(obj, trace_node, path, is_global, depth + 1);
            }
            _ => {}
        }
    }

    fn trace_object_assignment_target(
        &mut self,
        obj: &ObjectAssignmentTarget<'a>,
        trace_node: &'static TraceNode,
        path: &mut Vec<&'static str>,
        is_global: bool,
        depth: usize,
    ) {
        if depth >= MAX_TRACE_DEPTH {
            return;
        }
        for prop in &obj.properties {
            match prop {
                AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(id) => {
                    let Some((static_name, child)) = trace_node.child(id.binding.name.as_str())
                    else {
                        continue;
                    };
                    let pushed = !matches!(child.special, SpecialKind::GlobalRoot);
                    if pushed {
                        path.push(static_name);
                    }
                    if let Some(info) = child.read {
                        self.report(id.span, ReportKind::Read, path, info, is_global);
                    }
                    if let Some(sym_id) =
                        self.ctx.scoping().get_reference(id.binding.reference_id()).symbol_id()
                    {
                        self.trace_symbol(sym_id, child, path, is_global, depth + 1);
                    }
                    if pushed {
                        path.pop();
                    }
                }
                AssignmentTargetProperty::AssignmentTargetPropertyProperty(p) => {
                    let Some(name) = static_property_key_name(&p.name) else {
                        continue;
                    };
                    let Some((static_name, child)) = trace_node.child(name) else {
                        continue;
                    };
                    let pushed = !matches!(child.special, SpecialKind::GlobalRoot);
                    if pushed {
                        path.push(static_name);
                    }
                    if let Some(info) = child.read {
                        self.report(p.span, ReportKind::Read, path, info, is_global);
                    }
                    match &p.binding {
                        AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(with_default) => {
                            self.trace_assignment_target(
                                &with_default.binding,
                                child,
                                path,
                                is_global,
                                depth + 1,
                            );
                        }
                        _ => {
                            if let Some(target) = p.binding.as_assignment_target() {
                                self.trace_assignment_target(target, child, path, is_global, depth);
                            }
                        }
                    }
                    if pushed {
                        path.pop();
                    }
                }
            }
        }
    }

    fn trace_expression(
        &mut self,
        node_id: NodeId,
        trace_node: &'static TraceNode,
        path: &mut Vec<&'static str>,
        is_global: bool,
        depth: usize,
    ) {
        if depth >= MAX_TRACE_DEPTH {
            return;
        }

        let mut curr_id = node_id;
        let (parent_node, curr_span) = loop {
            let parent = self.ctx.nodes().parent_node(curr_id);
            let curr_span = self.ctx.nodes().kind(curr_id).span();
            match parent.kind() {
                AstKind::ParenthesizedExpression(_)
                | AstKind::ChainExpression(_)
                | AstKind::TSAsExpression(_)
                | AstKind::TSSatisfiesExpression(_)
                | AstKind::TSNonNullExpression(_)
                | AstKind::TSTypeAssertion(_)
                | AstKind::TSInstantiationExpression(_)
                | AstKind::LogicalExpression(_) => {
                    curr_id = parent.id();
                }
                AstKind::ConditionalExpression(cond)
                    if cond.consequent.span().contains_inclusive(curr_span)
                        || cond.alternate.span().contains_inclusive(curr_span) =>
                {
                    curr_id = parent.id();
                }
                AstKind::SequenceExpression(seq)
                    if seq
                        .expressions
                        .last()
                        .is_some_and(|e| e.span().contains_inclusive(curr_span)) =>
                {
                    curr_id = parent.id();
                }
                _ => break (parent, curr_span),
            }
        };

        match parent_node.kind() {
            AstKind::CallExpression(call) if call.callee.span().contains_inclusive(curr_span) => {
                if let Some(info) = trace_node.call {
                    self.report(call.span, ReportKind::Call, path, info, is_global);
                }
                if matches!(
                    trace_node.special,
                    SpecialKind::Require | SpecialKind::ProcessGetBuiltinModule
                ) && let Some(first_arg) = call.arguments.first().and_then(|a| a.as_expression())
                    && let Some(specifier) = static_string_from_expr(first_arg)
                    && let Some((canonical, mod_node)) = lookup_module(specifier)
                {
                    let mut mod_path = vec![canonical];
                    if let Some(info) = mod_node.read {
                        self.report(call.span, ReportKind::Read, &mod_path, info, false);
                    }
                    self.trace_expression(
                        parent_node.id(),
                        mod_node,
                        &mut mod_path,
                        false,
                        depth + 1,
                    );
                }
            }
            AstKind::NewExpression(new_expr)
                if new_expr.callee.span().contains_inclusive(curr_span) =>
            {
                if let Some(info) = trace_node.construct {
                    self.report(new_expr.span, ReportKind::Construct, path, info, is_global);
                }
            }
            AstKind::StaticMemberExpression(member)
                if member.object.span().contains_inclusive(curr_span) =>
            {
                self.trace_member_access(
                    parent_node.id(),
                    member.span,
                    member.property.name.as_str(),
                    trace_node,
                    path,
                    is_global,
                    depth,
                );
            }
            AstKind::ComputedMemberExpression(member)
                if member.object.span().contains_inclusive(curr_span) =>
            {
                if let Some(prop_name) = static_string_from_expr(&member.expression) {
                    self.trace_member_access(
                        parent_node.id(),
                        member.span,
                        prop_name,
                        trace_node,
                        path,
                        is_global,
                        depth,
                    );
                }
            }
            AstKind::VariableDeclarator(decl)
                if decl.init.as_ref().is_some_and(|e| e.span().contains_inclusive(curr_span)) =>
            {
                self.trace_binding_pattern(&decl.id, trace_node, path, is_global, depth + 1);
            }
            AstKind::FormalParameter(param)
                if param
                    .initializer
                    .as_ref()
                    .is_some_and(|e| e.span().contains_inclusive(curr_span)) =>
            {
                self.trace_binding_pattern(&param.pattern, trace_node, path, is_global, depth + 1);
            }
            AstKind::AssignmentPattern(assign)
                if assign.right.span().contains_inclusive(curr_span) =>
            {
                self.trace_binding_pattern(&assign.left, trace_node, path, is_global, depth + 1);
            }
            AstKind::AssignmentTargetWithDefault(assign)
                if assign.init.span().contains_inclusive(curr_span) =>
            {
                self.trace_assignment_target(
                    &assign.binding,
                    trace_node,
                    path,
                    is_global,
                    depth + 1,
                );
            }
            AstKind::AssignmentExpression(assign)
                if assign.operator == AssignmentOperator::Assign
                    && assign.right.span().contains_inclusive(curr_span) =>
            {
                self.trace_assignment_target(&assign.left, trace_node, path, is_global, depth + 1);
                self.trace_expression(parent_node.id(), trace_node, path, is_global, depth + 1);
            }
            _ => {}
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn trace_member_access(
        &mut self,
        member_node_id: NodeId,
        member_span: Span,
        prop_name: &str,
        trace_node: &'static TraceNode,
        path: &mut Vec<&'static str>,
        is_global: bool,
        depth: usize,
    ) {
        let Some((static_name, child)) = trace_node.child(prop_name) else {
            return;
        };

        let pushed = !matches!(child.special, SpecialKind::GlobalRoot);
        if pushed {
            path.push(static_name);
        }
        if let Some(info) = child.read {
            self.report(member_span, ReportKind::Read, path, info, is_global);
        }
        self.trace_expression(member_node_id, child, path, is_global, depth + 1);
        if pushed {
            path.pop();
        }
    }
}

impl Rule for NoDeprecatedApi {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext<'_>) {
        let min_version = self.0.version.as_deref().and_then(parse_min_semver);
        let mut tracker =
            Tracker { ctx, config: &self.0, min_version, visited_symbols: FxHashSet::default() };
        tracker.check_globals();
        tracker.check_esm();
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("Buffer.from('abc')", None, None),
        ("Buffer.alloc(10)", None, None),
        ("import { Buffer } from 'node:buffer'; Buffer.from('abc');", None, None),
        ("import fs from 'node:fs'; fs.readFileSync('a');", None, None),
        ("import util from 'node:util'; util.format('%s', 'a');", None, None),
        ("import zlib from 'node:zlib'; new zlib.Gzip();", None, None),
        ("const root = 1; console.log(root);", None, None),
        ("const obj = { root: 1 }; console.log(obj.root);", None, None),
        ("const r = root;", None, None),
        ("const g = GLOBAL;", None, None),
        (
            "GLOBAL = {}; GLOBAL.x;",
            None,
            Some(serde_json::json!({ "globals": { "GLOBAL": "writable" } })),
        ),
        ("Buffer = function () {}; new Buffer('x');", None, None),
        ("function f(Buffer: any) { return new Buffer('a'); }", None, None),
        ("import type * as Domain from 'domain'; export type D = typeof Domain;", None, None),
        ("const x = Buffer ? 1 : 2;", None, None),
        (
            "const b = new Buffer('a')",
            Some(serde_json::json!([{ "ignoreGlobalItems": ["new Buffer()"] }])),
            None,
        ),
        (
            "const b = Buffer('a')",
            Some(serde_json::json!([{ "ignoreGlobalItems": ["Buffer()"] }])),
            None,
        ),
        (
            "import domain from 'domain'",
            Some(serde_json::json!([{ "ignoreModuleItems": ["domain"] }])),
            None,
        ),
        (
            "import url from 'node:url'; url.parse('https://example.com');",
            Some(serde_json::json!([{ "ignoreModuleItems": ["url.parse"] }])),
            None,
        ),
        (
            "const { Buffer } = require('node:buffer'); new Buffer('x');",
            Some(serde_json::json!([{ "ignoreModuleItems": ["new buffer.Buffer()"] }])),
            None,
        ),
    ];

    let fail = vec![
        ("const b = new Buffer('x')", None, None),
        ("const b = Buffer('x')", None, None),
        (
            "const g = GLOBAL",
            None,
            Some(serde_json::json!({ "globals": { "GLOBAL": "readonly" } })),
        ),
        ("const r = root", None, Some(serde_json::json!({ "globals": { "root": "readonly" } }))),
        ("const g = global.GLOBAL", None, None),
        ("const r = globalThis.root", None, None),
        ("const x = Intl.v8BreakIterator", None, None),
        ("const ext = require.extensions", None, None),
        ("process.binding('fs')", None, None),
        ("process.env.NODE_REPL_HISTORY_FILE", None, None),
        ("process.report.triggerReport()", None, None),
        ("globalThis.Buffer('x')", None, None),
        ("new global.Buffer('x')", None, None),
        ("const B = Buffer; new B('x')", None, None),
        ("import domain from 'domain'", None, None),
        ("import punycode from 'node:punycode'", None, None),
        ("const sys = require('sys')", None, None),
        ("const sys = require('node:sys')", None, None),
        ("const sys = process.getBuiltinModule('node:sys')", None, None),
        ("import util from 'node:util'; util.isArray([])", None, None),
        ("import { exists } from 'node:fs'; exists('a', () => {})", None, None),
        ("const { exists } = require('fs'); exists('a', () => {})", None, None),
        ("const { parse } = process.getBuiltinModule('node:url'); parse('x')", None, None),
        ("import { Buffer } from 'node:buffer'; new Buffer('x')", None, None),
        ("import { Buffer } from 'safe-buffer'; Buffer('x')", None, None),
        (
            "import { EventEmitter } from 'node:events'; EventEmitter.listenerCount(e, 'x')",
            None,
            None,
        ),
        ("import zlib from 'node:zlib'; zlib.Gzip()", None, None),
        ("export * from 'domain'", None, None),
        ("export * from 'buffer'", None, None),
        ("export { exists } from 'node:fs'", None, None),
        ("const fs = require('node:fs'); fs['exists']('a', () => {})", None, None),
        ("const fs = require('fs') || {}; fs.exists('a');", None, None),
        ("const fs = cond ? require('fs') : null; fs.exists('a');", None, None),
        ("(0, require)('sys')", None, None),
        ("let Buffer; ({ Buffer } = require('buffer')); new Buffer('x');", None, None),
        ("let B; ({ Buffer: B } = require('buffer')); new B('x');", None, None),
        ("let m = require('fs'); m.exists('a'); m = require('util'); m.isArray([]);", None, None),
        ("function f(fs = require('fs')) { fs.exists('a'); }", None, None),
        ("const { a = require('fs') } = {}; a.exists('x');", None, None),
        ("let x, y; x = y = require('fs'); x.exists('a'); y.exists('b');", None, None),
        ("let x; (x = require('fs')).exists('a');", None, None),
        (
            "import path from 'path'; path._makeLong('a');",
            Some(serde_json::json!([{ "version": ">=8 <10" }])),
            None,
        ),
        (
            "import path from 'path'; path._makeLong('a');",
            Some(serde_json::json!([{ "version": "<10" }])),
            None,
        ),
    ];

    Tester::new(NoDeprecatedApi::NAME, NoDeprecatedApi::PLUGIN, pass, fail).test_and_snapshot();
}
