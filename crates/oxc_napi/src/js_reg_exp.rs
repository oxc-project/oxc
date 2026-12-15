use std::ptr;

use napi::{
    Env, Error, Status, Unknown,
    bindgen_prelude::{
        FnArgs, FromNapiValue, Function, JsObjectValue, JsValue, Object, ToNapiValue, TypeName,
        ValidateNapiValue,
    },
    sys,
};

/// Owned data copied from a JavaScript `RegExp`.
#[derive(Debug, Default, Clone)]
pub struct JsRegExp {
    /// Pattern source without delimiters.
    pub source: String,
    /// JavaScript regular expression flags.
    pub flags: String,
    /// Current match position used by global and sticky regular expressions.
    pub last_index: u32,
}

impl JsRegExp {
    /// Creates a regular expression with `lastIndex` set to zero.
    pub fn new(source: String, flags: String) -> Self {
        Self { source, flags, last_index: 0 }
    }
}

impl TypeName for JsRegExp {
    fn type_name() -> &'static str {
        "RegExp"
    }

    fn value_type() -> napi::ValueType {
        napi::ValueType::Object
    }
}

impl ValidateNapiValue for JsRegExp {}

impl FromNapiValue for JsRegExp {
    unsafe fn from_napi_value(env: sys::napi_env, napi_val: sys::napi_value) -> napi::Result<Self> {
        let object = Object::from_raw(env, napi_val);
        let Some(source) = reg_exp_source(Env::from(env), &object)? else {
            return Err(Error::new(Status::ObjectExpected, "Expected a RegExp object"));
        };

        Ok(Self {
            source,
            flags: object.get_named_property::<String>("flags")?,
            last_index: object.get_named_property::<u32>("lastIndex").unwrap_or_default(),
        })
    }
}

/// Reads `object`'s pattern through the `RegExp.prototype.source` getter, or returns `None` if
/// `object` isn't a regular expression.
///
/// The getter is the spec's brand check: it throws for an object without a regular expression's
/// internal slots, whichever realm created it. `instanceof` would only recognize this realm's
/// `RegExp`, and one created in a `node:vm` context (Vitest's `vmThreads` and `vmForks` pools) has
/// another `RegExp.prototype`. It would also accept an object that merely inherits from
/// `RegExp.prototype`.
fn reg_exp_source(env: Env, object: &Object) -> napi::Result<Option<String>> {
    let raw_env = env.raw();
    let global = env.get_global()?;
    let constructor = global.get_named_property::<Function<Unknown, ()>>("RegExp")?;
    let prototype = constructor.get_named_property::<Object>("prototype")?;
    // The getter returns "(?:)" for `RegExp.prototype`, which isn't a regular expression.
    let mut is_prototype = false;
    // SAFETY: both values belong to `raw_env`, which is the current environment.
    let status = unsafe {
        sys::napi_strict_equals(raw_env, object.raw(), prototype.raw(), &raw mut is_prototype)
    };
    if status != sys::Status::napi_ok {
        return Err(Error::new(Status::from(status), "Failed to compare with RegExp.prototype"));
    }
    if is_prototype {
        return Ok(None);
    }
    let object_constructor = global.get_named_property::<Function<Unknown, ()>>("Object")?;
    let get_own_property_descriptor = object_constructor
        .get_named_property::<Function<FnArgs<(Object, &str)>, Object>>(
            "getOwnPropertyDescriptor",
        )?;
    let descriptor = get_own_property_descriptor.call(FnArgs::from((prototype, "source")))?;
    let getter = descriptor.get_named_property::<Unknown>("get")?;
    let mut result = ptr::null_mut();
    // SAFETY: the getter and receiver belong to `raw_env`; the call passes no arguments.
    let status = unsafe {
        sys::napi_call_function(
            raw_env,
            object.raw(),
            getter.raw(),
            0,
            ptr::null(),
            &raw mut result,
        )
    };
    match status {
        // SAFETY: `result` is the getter's return value in `raw_env`.
        sys::Status::napi_ok => Ok(Some(unsafe { String::from_napi_value(raw_env, result) }?)),
        sys::Status::napi_pending_exception => {
            // Not a regular expression: drop the getter's TypeError.
            let mut exception = ptr::null_mut();
            // SAFETY: `raw_env` has a pending exception, which this clears.
            let status =
                unsafe { sys::napi_get_and_clear_last_exception(raw_env, &raw mut exception) };
            if status != sys::Status::napi_ok {
                return Err(Error::new(Status::from(status), "Failed to clear an exception"));
            }
            Ok(None)
        }
        _ => Err(Error::new(Status::from(status), "Failed to read RegExp.prototype.source")),
    }
}

impl ToNapiValue for JsRegExp {
    unsafe fn to_napi_value(env: sys::napi_env, value: Self) -> napi::Result<sys::napi_value> {
        let global = Env::from(env).get_global()?;
        let constructor =
            global.get_named_property::<Function<FnArgs<(String, String)>, Unknown>>("RegExp")?;
        let object = constructor.new_instance(FnArgs::from((value.source, value.flags)))?;
        let mut object = Object::from_raw(env, object.raw());
        if value.last_index != 0 {
            object.set_named_property("lastIndex", value.last_index)?;
        }
        Ok(object.raw())
    }
}
