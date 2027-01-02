//! All registered lint rules.
//!
//! New rules need to be added to these `mod` statements.
//! Then run `cargo lintgen` to regenerate the RuleEnum and RuleRunnerImpls.

/// <https://github.com/import-js/eslint-plugin-import>
pub(crate) mod import {
    pub mod consistent_type_specifier_style;
    pub mod default;
    pub mod export;
    pub mod exports_last;
    pub mod extensions;
    pub mod first;
    pub mod group_exports;
    pub mod max_dependencies;
    pub mod named;
    pub mod namespace;
    pub mod newline_after_import;
    pub mod no_absolute_path;
    pub mod no_amd;
    pub mod no_anonymous_default_export;
    pub mod no_commonjs;
    pub mod no_cycle;
    pub mod no_default_export;
    pub mod no_duplicates;
    pub mod no_dynamic_require;
    pub mod no_empty_named_blocks;
    pub mod no_import_module_exports;
    pub mod no_mutable_exports;
    pub mod no_named_as_default;
    pub mod no_named_as_default_member;
    pub mod no_named_default;
    pub mod no_named_export;
    pub mod no_namespace;
    pub mod no_nodejs_modules;
    pub mod no_relative_packages;
    pub mod no_relative_parent_imports;
    pub mod no_self_import;
    pub mod no_unassigned_import;
    pub mod no_webpack_loader_syntax;
    pub mod prefer_default_export;
    pub mod unambiguous;
}

/// <https://github.com/eslint/eslint>
pub(crate) mod eslint {
    pub mod accessor_pairs;
    pub mod array_callback_return;
    pub mod arrow_body_style;
    pub mod block_scoped_var;
    pub mod capitalized_comments;
    pub mod class_methods_use_this;
    pub mod complexity;
    pub mod constructor_super;
    pub mod curly;
    pub mod default_case;
    pub mod default_case_last;
    pub mod default_param_last;
    pub mod eqeqeq;
    pub mod for_direction;
    pub mod func_name_matching;
    pub mod func_names;
    pub mod func_style;
    pub mod getter_return;
    pub mod grouped_accessor_pairs;
    pub mod guard_for_in;
    pub mod id_denylist;
    pub mod id_length;
    pub mod id_match;
    pub mod init_declarations;
    pub mod logical_assignment_operators;
    pub mod max_classes_per_file;
    pub mod max_depth;
    pub mod max_lines;
    pub mod max_lines_per_function;
    pub mod max_nested_callbacks;
    pub mod max_params;
    pub mod max_statements;
    pub mod new_cap;
    pub mod no_alert;
    pub mod no_array_constructor;
    pub mod no_async_promise_executor;
    pub mod no_await_in_loop;
    pub mod no_bitwise;
    pub mod no_caller;
    pub mod no_case_declarations;
    pub mod no_class_assign;
    pub mod no_compare_neg_zero;
    pub mod no_cond_assign;
    pub mod no_console;
    pub mod no_const_assign;
    pub mod no_constant_binary_expression;
    pub mod no_constant_condition;
    pub mod no_constructor_return;
    pub mod no_continue;
    pub mod no_control_regex;
    pub mod no_debugger;
    pub mod no_delete_var;
    pub mod no_div_regex;
    pub mod no_dupe_class_members;
    pub mod no_dupe_else_if;
    pub mod no_dupe_keys;
    pub mod no_duplicate_case;
    pub mod no_duplicate_imports;
    pub mod no_else_return;
    pub mod no_empty;
    pub mod no_empty_character_class;
    pub mod no_empty_function;
    pub mod no_empty_pattern;
    pub mod no_empty_static_block;
    pub mod no_eq_null;
    pub mod no_eval;
    pub mod no_ex_assign;
    pub mod no_extend_native;
    pub mod no_extra_bind;
    pub mod no_extra_boolean_cast;
    pub mod no_extra_label;
    pub mod no_fallthrough;
    pub mod no_func_assign;
    pub mod no_global_assign;
    pub mod no_implicit_coercion;
    pub mod no_implicit_globals;
    pub mod no_implied_eval;
    pub mod no_import_assign;
    pub mod no_inline_comments;
    pub mod no_inner_declarations;
    pub mod no_invalid_regexp;
    pub mod no_irregular_whitespace;
    pub mod no_iterator;
    pub mod no_label_var;
    pub mod no_labels;
    pub mod no_lone_blocks;
    pub mod no_lonely_if;
    pub mod no_loop_func;
    pub mod no_loss_of_precision;
    pub mod no_magic_numbers;
    pub mod no_misleading_character_class;
    pub mod no_multi_assign;
    pub mod no_multi_str;
    pub mod no_negated_condition;
    pub mod no_nested_ternary;
    pub mod no_new;
    pub mod no_new_func;
    pub mod no_new_native_nonconstructor;
    pub mod no_new_wrappers;
    pub mod no_nonoctal_decimal_escape;
    pub mod no_obj_calls;
    pub mod no_object_constructor;
    pub mod no_param_reassign;
    pub mod no_plusplus;
    pub mod no_promise_executor_return;
    pub mod no_proto;
    pub mod no_prototype_builtins;
    pub mod no_redeclare;
    pub mod no_regex_spaces;
    pub mod no_restricted_exports;
    pub mod no_restricted_globals;
    pub mod no_restricted_imports;
    pub mod no_restricted_properties;
    pub mod no_return_assign;
    pub mod no_script_url;
    pub mod no_self_assign;
    pub mod no_self_compare;
    pub mod no_sequences;
    pub mod no_setter_return;
    pub mod no_shadow;
    pub mod no_shadow_restricted_names;
    pub mod no_sparse_arrays;
    pub mod no_template_curly_in_string;
    pub mod no_ternary;
    pub mod no_this_before_super;
    pub mod no_throw_literal;
    pub mod no_unassigned_vars;
    pub mod no_undef;
    pub mod no_undefined;
    pub mod no_underscore_dangle;
    pub mod no_unexpected_multiline;
    pub mod no_unmodified_loop_condition;
    pub mod no_unneeded_ternary;
    pub mod no_unreachable;
    pub mod no_unreachable_loop;
    pub mod no_unsafe_finally;
    pub mod no_unsafe_negation;
    pub mod no_unsafe_optional_chaining;
    pub mod no_unused_expressions;
    pub mod no_unused_labels;
    pub mod no_unused_private_class_members;
    pub mod no_unused_vars;
    pub mod no_use_before_define;
    pub mod no_useless_assignment;
    pub mod no_useless_backreference;
    pub mod no_useless_call;
    pub mod no_useless_catch;
    pub mod no_useless_computed_key;
    pub mod no_useless_concat;
    pub mod no_useless_constructor;
    pub mod no_useless_escape;
    pub mod no_useless_rename;
    pub mod no_useless_return;
    pub mod no_var;
    pub mod no_void;
    pub mod no_warning_comments;
    pub mod no_with;
    pub mod object_shorthand;
    pub mod one_var;
    pub mod operator_assignment;
    pub mod prefer_arrow_callback;
    pub mod prefer_const;
    pub mod prefer_destructuring;
    pub mod prefer_exponentiation_operator;
    pub mod prefer_named_capture_group;
    pub mod prefer_numeric_literals;
    pub mod prefer_object_has_own;
    pub mod prefer_object_spread;
    pub mod prefer_promise_reject_errors;
    pub mod prefer_regex_literals;
    pub mod prefer_rest_params;
    pub mod prefer_spread;
    pub mod prefer_template;
    pub mod preserve_caught_error;
    pub mod radix;
    pub mod require_await;
    pub mod require_unicode_regexp;
    pub mod require_yield;
    pub mod sort_imports;
    pub mod sort_keys;
    pub mod sort_vars;
    pub mod symbol_description;
    pub mod unicode_bom;
    pub mod use_isnan;
    pub mod valid_typeof;
    pub mod vars_on_top;
    pub mod yoda;
}

/// <https://github.com/typescript-eslint/typescript-eslint>
pub(crate) mod typescript {
    pub mod adjacent_overload_signatures;
    pub mod array_type;
    pub mod await_thenable;
    pub mod ban_ts_comment;
    pub mod ban_tslint_comment;
    pub mod ban_types;
    pub mod class_literal_property_style;
    pub mod consistent_generic_constructors;
    pub mod consistent_indexed_object_style;
    pub mod consistent_return;
    pub mod consistent_type_assertions;
    pub mod consistent_type_definitions;
    pub mod consistent_type_exports;
    pub mod consistent_type_imports;
    pub mod dot_notation;
    pub mod explicit_function_return_type;
    pub mod explicit_member_accessibility;
    pub mod explicit_module_boundary_types;
    pub mod method_signature_style;
    pub mod no_array_delete;
    pub mod no_base_to_string;
    pub mod no_confusing_non_null_assertion;
    pub mod no_confusing_void_expression;
    pub mod no_deprecated;
    pub mod no_duplicate_enum_values;
    pub mod no_duplicate_type_constituents;
    pub mod no_dynamic_delete;
    pub mod no_empty_interface;
    pub mod no_empty_object_type;
    pub mod no_explicit_any;
    pub mod no_extra_non_null_assertion;
    pub mod no_extraneous_class;
    pub mod no_floating_promises;
    pub mod no_for_in_array;
    pub mod no_generated_empty_object_type;
    pub mod no_implied_eval;
    pub mod no_import_type_side_effects;
    pub mod no_inferrable_types;
    pub mod no_invalid_void_type;
    pub mod no_meaningless_void_operator;
    pub mod no_misused_new;
    pub mod no_misused_promises;
    pub mod no_misused_spread;
    pub mod no_mixed_enums;
    pub mod no_namespace;
    pub mod no_non_null_asserted_nullish_coalescing;
    pub mod no_non_null_asserted_optional_chain;
    pub mod no_non_null_assertion;
    pub mod no_redundant_type_constituents;
    pub mod no_require_imports;
    pub mod no_restricted_types;
    pub mod no_this_alias;
    pub mod no_unnecessary_boolean_literal_compare;
    pub mod no_unnecessary_condition;
    pub mod no_unnecessary_parameter_property_assignment;
    pub mod no_unnecessary_qualifier;
    pub mod no_unnecessary_template_expression;
    pub mod no_unnecessary_type_arguments;
    pub mod no_unnecessary_type_assertion;
    pub mod no_unnecessary_type_constraint;
    pub mod no_unnecessary_type_conversion;
    pub mod no_unnecessary_type_parameters;
    pub mod no_unsafe_argument;
    pub mod no_unsafe_assignment;
    pub mod no_unsafe_call;
    pub mod no_unsafe_class_instance_assignment;
    pub mod no_unsafe_declaration_merging;
    pub mod no_unsafe_enum_assignment;
    pub mod no_unsafe_enum_comparison;
    pub mod no_unsafe_function_type;
    pub mod no_unsafe_member_access;
    pub mod no_unsafe_return;
    pub mod no_unsafe_type_assertion;
    pub mod no_unsafe_unary_minus;
    pub mod no_useless_default_assignment;
    pub mod no_useless_empty_export;
    pub mod no_var_requires;
    pub mod no_wrapper_object_types;
    pub mod non_nullable_type_assertion_style;
    pub mod only_throw_error;
    pub mod parameter_properties;
    pub mod prefer_as_const;
    pub mod prefer_enum_initializers;
    pub mod prefer_find;
    pub mod prefer_for_of;
    pub mod prefer_function_type;
    pub mod prefer_includes;
    pub mod prefer_literal_enum_member;
    pub mod prefer_namespace_keyword;
    pub mod prefer_nullish_coalescing;
    pub mod prefer_optional_chain;
    pub mod prefer_promise_reject_errors;
    pub mod prefer_readonly;
    pub mod prefer_readonly_parameter_types;
    pub mod prefer_reduce_type_parameter;
    pub mod prefer_regexp_exec;
    pub mod prefer_return_this_type;
    pub mod prefer_string_starts_ends_with;
    pub mod prefer_ts_expect_error;
    pub mod promise_function_async;
    pub mod related_getter_setter_pairs;
    pub mod require_array_sort_compare;
    pub mod require_await;
    pub mod restrict_plus_operands;
    pub mod restrict_template_expressions;
    pub mod return_await;
    pub mod strict_boolean_expressions;
    pub mod strict_void_return;
    pub mod switch_exhaustiveness_check;
    pub mod triple_slash_reference;
    pub mod unbound_method;
    pub mod unified_signatures;
    pub mod use_unknown_in_catch_callback_variable;
}

/// <https://github.com/jest-community/eslint-plugin-jest>
pub(crate) mod jest {
    pub mod consistent_test_it;
    pub mod expect_expect;
    pub mod max_expects;
    pub mod max_nested_describe;
    pub mod no_alias_methods;
    pub mod no_commented_out_tests;
    pub mod no_conditional_expect;
    pub mod no_conditional_in_test;
    pub mod no_confusing_set_timeout;
    pub mod no_deprecated_functions;
    pub mod no_disabled_tests;
    pub mod no_done_callback;
    pub mod no_duplicate_hooks;
    pub mod no_export;
    pub mod no_focused_tests;
    pub mod no_hooks;
    pub mod no_identical_title;
    pub mod no_interpolation_in_snapshots;
    pub mod no_jasmine_globals;
    pub mod no_large_snapshots;
    pub mod no_mocks_import;
    pub mod no_restricted_jest_methods;
    pub mod no_restricted_matchers;
    pub mod no_standalone_expect;
    pub mod no_test_prefixes;
    pub mod no_test_return_statement;
    pub mod no_unneeded_async_expect_function;
    pub mod no_untyped_mock_factory;
    pub mod padding_around_after_all_blocks;
    pub mod padding_around_after_each_blocks;
    pub mod padding_around_all;
    pub mod padding_around_before_all_blocks;
    pub mod padding_around_before_each_blocks;
    pub mod padding_around_describe_blocks;
    pub mod padding_around_expect_groups;
    pub mod padding_around_test_blocks;
    pub mod prefer_called_with;
    pub mod prefer_comparison_matcher;
    pub mod prefer_each;
    pub mod prefer_ending_with_an_expect;
    pub mod prefer_equality_matcher;
    pub mod prefer_expect_assertions;
    pub mod prefer_expect_resolves;
    pub mod prefer_hooks_in_order;
    pub mod prefer_hooks_on_top;
    pub mod prefer_importing_jest_globals;
    pub mod prefer_jest_mocked;
    pub mod prefer_lowercase_title;
    pub mod prefer_mock_promise_shorthand;
    pub mod prefer_mock_return_shorthand;
    pub mod prefer_snapshot_hint;
    pub mod prefer_spy_on;
    pub mod prefer_strict_equal;
    pub mod prefer_to_be;
    pub mod prefer_to_contain;
    pub mod prefer_to_have_been_called;
    pub mod prefer_to_have_been_called_times;
    pub mod prefer_to_have_length;
    pub mod prefer_todo;
    pub mod require_hook;
    pub mod require_to_throw_message;
    pub mod require_top_level_describe;
    pub mod valid_describe_callback;
    pub mod valid_expect;
    pub mod valid_expect_in_promise;
    pub mod valid_title;
}

macro_rules! declare_react_compiler_lint {
    (
        $(#[$intro:meta])*
        unlinked_upstream = $upstream_rule:literal,
        $(#[$rest:meta])*
        $name:ident,
        react,
        $category:ident,
        $($options:tt)*
    ) => {
        oxc_macros::declare_oxc_lint!(
            $(#[$intro])*
            #[doc = "Powered by the React Compiler, which runs once per file and is shared"]
            #[doc = "with the other React Compiler rules. Port of"]
            #[doc = concat!("`react-hooks/", $upstream_rule, "`.")]
            $(#[$rest])*
            $name,
            react,
            $category,
            $($options)*
        );
    };
    (
        $(#[$intro:meta])*
        upstream = $upstream_rule:literal,
        $(#[$rest:meta])*
        $name:ident,
        react,
        $category:ident,
        $($options:tt)*
    ) => {
        oxc_macros::declare_oxc_lint!(
            $(#[$intro])*
            #[doc = "Powered by the React Compiler, which runs once per file and is shared"]
            #[doc = "with the other React Compiler rules. Port of"]
            #[doc = concat!(
                "[`react-hooks/",
                $upstream_rule,
                "`](https://react.dev/reference/eslint-plugin-react-hooks/lints/",
                $upstream_rule,
                ").",
            )]
            $(#[$rest])*
            $name,
            react,
            $category,
            $($options)*
        );
    };
}

/// <https://github.com/jsx-eslint/eslint-plugin-react>
pub(crate) mod react {
    pub mod button_has_type;
    pub mod capitalized_calls;
    pub mod checked_requires_onchange_or_readonly;
    pub mod display_name;
    pub mod error_boundaries;
    pub mod exhaustive_deps;
    pub mod exhaustive_effect_dependencies;
    pub mod forbid_component_props;
    pub mod forbid_dom_props;
    pub mod forbid_elements;
    pub mod forward_ref_uses_ref;
    pub mod function_component_definition;
    pub mod globals;
    pub mod hook_use_state;
    pub mod hooks;
    pub mod iframe_missing_sandbox;
    pub mod immutability;
    pub mod incompatible_library;
    pub mod invariant;
    pub mod jsx_boolean_value;
    pub mod jsx_curly_brace_presence;
    pub mod jsx_filename_extension;
    pub mod jsx_fragments;
    pub mod jsx_handler_names;
    pub mod jsx_key;
    pub mod jsx_max_depth;
    pub mod jsx_no_comment_textnodes;
    pub mod jsx_no_constructed_context_values;
    pub mod jsx_no_duplicate_props;
    pub mod jsx_no_literals;
    pub mod jsx_no_script_url;
    pub mod jsx_no_target_blank;
    pub mod jsx_no_undef;
    pub mod jsx_no_useless_fragment;
    pub mod jsx_pascal_case;
    pub mod jsx_props_no_spread_multi;
    pub mod jsx_props_no_spreading;
    pub mod memo_dependencies;
    pub mod no_array_index_key;
    pub mod no_children_prop;
    pub mod no_clone_element;
    pub mod no_danger;
    pub mod no_danger_with_children;
    pub mod no_deriving_state_in_effects;
    pub mod no_did_mount_set_state;
    pub mod no_did_update_set_state;
    pub mod no_direct_mutation_state;
    pub mod no_find_dom_node;
    pub mod no_is_mounted;
    pub mod no_multi_comp;
    pub mod no_namespace;
    pub mod no_object_type_as_default_prop;
    pub mod no_react_children;
    pub mod no_redundant_should_component_update;
    pub mod no_render_return_value;
    pub mod no_set_state;
    pub mod no_string_refs;
    pub mod no_this_in_sfc;
    pub mod no_unescaped_entities;
    pub mod no_unknown_property;
    pub mod no_unsafe;
    pub mod no_unstable_nested_components;
    pub mod no_will_update_set_state;
    pub mod only_export_components;
    pub mod prefer_es6_class;
    pub mod prefer_function_component;
    pub mod preserve_manual_memoization;
    pub mod purity;
    pub mod react_in_jsx_scope;
    pub mod refs;
    pub mod require_render_return;
    pub mod rule_suppression;
    pub mod rules_of_hooks;
    pub mod self_closing_comp;
    pub mod set_state_in_effect;
    pub mod set_state_in_render;
    pub mod state_in_constructor;
    pub mod static_components;
    pub mod style_prop_object;
    pub mod syntax;
    pub mod todo;
    pub mod unsupported_syntax;
    pub mod use_memo;
    pub mod void_dom_elements_no_children;
    pub mod void_use_memo;
}

/// <https://github.com/cvazac/eslint-plugin-react-perf>
pub(crate) mod react_perf {
    pub mod jsx_no_jsx_as_prop;
    pub mod jsx_no_new_array_as_prop;
    pub mod jsx_no_new_function_as_prop;
    pub mod jsx_no_new_object_as_prop;
}

/// <https://github.com/sindresorhus/eslint-plugin-unicorn>
pub(crate) mod unicorn {
    pub mod catch_error_name;
    pub mod consistent_assert;
    pub mod consistent_date_clone;
    pub mod consistent_empty_array_spread;
    pub mod consistent_existence_index_check;
    pub mod consistent_function_scoping;
    pub mod consistent_template_literal_escape;
    pub mod custom_error_definition;
    pub mod empty_brace_spaces;
    pub mod error_message;
    pub mod escape_case;
    pub mod explicit_length_check;
    pub mod explicit_timer_delay;
    pub mod filename_case;
    pub mod import_style;
    pub mod max_nested_calls;
    pub mod new_for_builtins;
    pub mod no_abusive_eslint_disable;
    pub mod no_accessor_recursion;
    pub mod no_anonymous_default_export;
    pub mod no_array_callback_reference;
    pub mod no_array_fill_with_reference_type;
    pub mod no_array_for_each;
    pub mod no_array_method_this_argument;
    pub mod no_array_reduce;
    pub mod no_array_reverse;
    pub mod no_array_sort;
    pub mod no_await_expression_member;
    pub mod no_await_in_promise_methods;
    pub mod no_confusing_array_with;
    pub mod no_console_spaces;
    pub mod no_document_cookie;
    pub mod no_empty_file;
    pub mod no_hex_escape;
    pub mod no_immediate_mutation;
    pub mod no_instanceof_array;
    pub mod no_instanceof_builtins;
    pub mod no_invalid_fetch_options;
    pub mod no_invalid_remove_event_listener;
    pub mod no_length_as_slice_end;
    pub mod no_lonely_if;
    pub mod no_magic_array_flat_depth;
    pub mod no_negated_condition;
    pub mod no_negation_in_equality_check;
    pub mod no_nested_ternary;
    pub mod no_new_array;
    pub mod no_new_buffer;
    pub mod no_null;
    pub mod no_object_as_default_parameter;
    pub mod no_process_exit;
    pub mod no_single_promise_in_promise_methods;
    pub mod no_static_only_class;
    pub mod no_thenable;
    pub mod no_this_assignment;
    pub mod no_typeof_undefined;
    pub mod no_unnecessary_array_flat_depth;
    pub mod no_unnecessary_array_splice_count;
    pub mod no_unnecessary_await;
    pub mod no_unnecessary_slice_end;
    pub mod no_unreadable_array_destructuring;
    pub mod no_unreadable_iife;
    pub mod no_useless_collection_argument;
    pub mod no_useless_error_capture_stack_trace;
    pub mod no_useless_fallback_in_spread;
    pub mod no_useless_iterator_to_array;
    pub mod no_useless_length_check;
    pub mod no_useless_promise_resolve_reject;
    pub mod no_useless_spread;
    pub mod no_useless_switch_case;
    pub mod no_useless_undefined;
    pub mod no_zero_fractions;
    pub mod number_literal_case;
    pub mod numeric_separators_style;
    pub mod prefer_add_event_listener;
    pub mod prefer_array_find;
    pub mod prefer_array_flat;
    pub mod prefer_array_flat_map;
    pub mod prefer_array_index_of;
    pub mod prefer_array_some;
    pub mod prefer_at;
    pub mod prefer_bigint_literals;
    pub mod prefer_blob_reading_methods;
    pub mod prefer_class_fields;
    pub mod prefer_classlist_toggle;
    pub mod prefer_code_point;
    pub mod prefer_date_now;
    pub mod prefer_default_parameters;
    pub mod prefer_dom_node_append;
    pub mod prefer_dom_node_dataset;
    pub mod prefer_dom_node_remove;
    pub mod prefer_dom_node_text_content;
    pub mod prefer_event_target;
    pub mod prefer_export_from;
    pub mod prefer_global_this;
    pub mod prefer_import_meta_properties;
    pub mod prefer_includes;
    pub mod prefer_keyboard_event_key;
    pub mod prefer_logical_operator_over_ternary;
    pub mod prefer_math_min_max;
    pub mod prefer_math_trunc;
    pub mod prefer_modern_dom_apis;
    pub mod prefer_modern_math_apis;
    pub mod prefer_module;
    pub mod prefer_native_coercion_functions;
    pub mod prefer_negative_index;
    pub mod prefer_node_protocol;
    pub mod prefer_number_coercion;
    pub mod prefer_number_properties;
    pub mod prefer_object_from_entries;
    pub mod prefer_optional_catch_binding;
    pub mod prefer_prototype_methods;
    pub mod prefer_query_selector;
    pub mod prefer_reflect_apply;
    pub mod prefer_regexp_test;
    pub mod prefer_response_static_json;
    pub mod prefer_set_has;
    pub mod prefer_set_size;
    pub mod prefer_single_call;
    pub mod prefer_spread;
    pub mod prefer_string_raw;
    pub mod prefer_string_replace_all;
    pub mod prefer_string_slice;
    pub mod prefer_string_starts_ends_with;
    pub mod prefer_string_trim_start_end;
    pub mod prefer_structured_clone;
    pub mod prefer_ternary;
    pub mod prefer_top_level_await;
    pub mod prefer_type_error;
    pub mod relative_url_style;
    pub mod require_array_join_separator;
    pub mod require_module_attributes;
    pub mod require_module_specifiers;
    pub mod require_number_to_fixed_digits_argument;
    pub mod require_post_message_target_origin;
    pub mod switch_case_braces;
    pub mod switch_case_break_position;
    pub mod text_encoding_identifier_case;
    pub mod throw_new_error;
}

/// <https://github.com/jsx-eslint/eslint-plugin-jsx-a11y>
pub(crate) mod jsx_a11y {
    pub mod alt_text;
    pub mod anchor_ambiguous_text;
    pub mod anchor_has_content;
    pub mod anchor_is_valid;
    pub mod aria_activedescendant_has_tabindex;
    pub mod aria_props;
    pub mod aria_proptypes;
    pub mod aria_role;
    pub mod aria_unsupported_elements;
    pub mod autocomplete_valid;
    pub mod click_events_have_key_events;
    pub mod control_has_associated_label;
    pub mod heading_has_content;
    pub mod html_has_lang;
    pub mod iframe_has_title;
    pub mod img_redundant_alt;
    pub mod interactive_supports_focus;
    pub mod label_has_associated_control;
    pub mod lang;
    pub mod media_has_caption;
    pub mod mouse_events_have_key_events;
    pub mod no_access_key;
    pub mod no_aria_hidden_on_focusable;
    pub mod no_autofocus;
    pub mod no_distracting_elements;
    pub mod no_interactive_element_to_noninteractive_role;
    pub mod no_noninteractive_element_interactions;
    pub mod no_noninteractive_element_to_interactive_role;
    pub mod no_noninteractive_tabindex;
    pub mod no_redundant_roles;
    pub mod no_static_element_interactions;
    pub mod prefer_tag_over_role;
    pub mod role_has_required_aria_props;
    pub mod role_supports_aria_props;
    pub mod scope;
    pub mod tabindex_no_positive;
}

pub(crate) mod oxc {
    pub mod approx_constant;
    pub mod bad_array_method_on_arguments;
    pub mod bad_bitwise_operator;
    pub mod bad_char_at_comparison;
    pub mod bad_comparison_sequence;
    pub mod bad_match_all_arg;
    pub mod bad_min_max_func;
    pub mod bad_object_literal_comparison;
    pub mod bad_replace_all_arg;
    pub mod branches_sharing_code;
    pub mod const_comparisons;
    pub mod double_comparisons;
    pub mod erasing_op;
    pub mod misrefactored_assign_op;
    pub mod missing_throw;
    pub mod no_accumulating_spread;
    pub mod no_async_await;
    pub mod no_async_endpoint_handlers;
    pub mod no_barrel_file;
    pub mod no_const_enum;
    pub mod no_map_spread;
    pub mod no_optional_chaining;
    pub mod no_rest_spread_properties;
    pub mod no_this_in_exported_function;
    pub mod number_arg_out_of_range;
    pub mod only_used_in_recursion;
    pub mod uninvoked_array_callback;
}

/// <https://github.com/vercel/next.js/tree/canary/packages/eslint-plugin-next>
pub(crate) mod nextjs {
    pub mod google_font_display;
    pub mod google_font_preconnect;
    pub mod inline_script_id;
    pub mod next_script_for_ga;
    pub mod no_assign_module_variable;
    pub mod no_async_client_component;
    pub mod no_before_interactive_script_outside_document;
    pub mod no_css_tags;
    pub mod no_document_import_in_page;
    pub mod no_duplicate_head;
    pub mod no_head_element;
    pub mod no_head_import_in_document;
    pub mod no_html_link_for_pages;
    pub mod no_img_element;
    pub mod no_page_custom_font;
    pub mod no_script_component_in_head;
    pub mod no_styled_jsx_in_document;
    pub mod no_sync_scripts;
    pub mod no_title_in_document_head;
    pub mod no_typos;
    pub mod no_unwanted_polyfillio;
}

/// <https://github.com/gajus/eslint-plugin-jsdoc>
pub(crate) mod jsdoc {
    pub mod check_access;
    pub mod check_property_names;
    pub mod check_tag_names;
    pub mod empty_tags;
    pub mod implements_on_classes;
    pub mod no_bad_blocks;
    pub mod no_blank_blocks;
    pub mod no_defaults;
    pub mod require_asterisk_prefix;
    pub mod require_hyphen_before_param_description;
    pub mod require_param;
    pub mod require_param_description;
    pub mod require_param_name;
    pub mod require_param_type;
    pub mod require_property;
    pub mod require_property_description;
    pub mod require_property_name;
    pub mod require_property_type;
    pub mod require_returns;
    pub mod require_returns_description;
    pub mod require_returns_type;
    pub mod require_template_description;
    pub mod require_throws_description;
    pub mod require_throws_type;
    pub mod require_yields;
    pub mod require_yields_description;
    pub mod require_yields_type;
}

/// <https://github.com/eslint-community/eslint-plugin-promise>
pub(crate) mod promise {
    pub mod always_return;
    pub mod avoid_new;
    pub mod catch_or_return;
    pub mod no_callback_in_promise;
    pub mod no_multiple_resolved;
    pub mod no_nesting;
    pub mod no_new_statics;
    pub mod no_promise_in_callback;
    pub mod no_return_in_finally;
    pub mod no_return_wrap;
    pub mod param_names;
    pub mod prefer_await_to_callbacks;
    pub mod prefer_await_to_then;
    pub mod prefer_catch;
    pub mod spec_only;
    pub mod valid_params;
}

/// <https://github.com/vitest-dev/eslint-plugin-vitest>
pub(crate) mod vitest {
    pub mod consistent_each_for;
    pub mod consistent_test_filename;
    pub mod consistent_test_it;
    pub mod consistent_vitest_vi;
    pub mod expect_expect;
    pub mod hoisted_apis_on_top;
    pub mod max_expects;
    pub mod max_nested_describe;
    pub mod no_alias_methods;
    pub mod no_commented_out_tests;
    pub mod no_conditional_expect;
    pub mod no_conditional_in_test;
    pub mod no_conditional_tests;
    pub mod no_disabled_tests;
    pub mod no_duplicate_hooks;
    pub mod no_focused_tests;
    pub mod no_hooks;
    pub mod no_identical_title;
    pub mod no_import_node_test;
    pub mod no_importing_vitest_globals;
    pub mod no_interpolation_in_snapshots;
    pub mod no_large_snapshots;
    pub mod no_mocks_import;
    pub mod no_restricted_matchers;
    pub mod no_restricted_vi_methods;
    pub mod no_standalone_expect;
    pub mod no_test_prefixes;
    pub mod no_test_return_statement;
    pub mod no_unneeded_async_expect_function;
    pub mod padding_around_after_all_blocks;
    pub mod padding_around_after_each_blocks;
    pub mod padding_around_all;
    pub mod padding_around_before_all_blocks;
    pub mod padding_around_before_each_blocks;
    pub mod padding_around_describe_blocks;
    pub mod padding_around_expect_groups;
    pub mod padding_around_test_blocks;
    pub mod prefer_called_exactly_once_with;
    pub mod prefer_called_once;
    pub mod prefer_called_times;
    pub mod prefer_called_with;
    pub mod prefer_comparison_matcher;
    pub mod prefer_describe_function_title;
    pub mod prefer_each;
    pub mod prefer_equality_matcher;
    pub mod prefer_expect_assertions;
    pub mod prefer_expect_resolves;
    pub mod prefer_expect_type_of;
    pub mod prefer_hooks_in_order;
    pub mod prefer_hooks_on_top;
    pub mod prefer_import_in_mock;
    pub mod prefer_importing_vitest_globals;
    pub mod prefer_lowercase_title;
    pub mod prefer_mock_promise_shorthand;
    pub mod prefer_mock_return_shorthand;
    pub mod prefer_snapshot_hint;
    pub mod prefer_spy_on;
    pub mod prefer_strict_boolean_matchers;
    pub mod prefer_strict_equal;
    pub mod prefer_to_be;
    pub mod prefer_to_be_falsy;
    pub mod prefer_to_be_object;
    pub mod prefer_to_be_truthy;
    pub mod prefer_to_contain;
    pub mod prefer_to_have_been_called_times;
    pub mod prefer_to_have_length;
    pub mod prefer_todo;
    pub mod require_awaited_expect_poll;
    pub mod require_hook;
    pub mod require_local_test_context_for_concurrent_snapshots;
    pub mod require_mock_type_parameters;
    pub mod require_test_timeout;
    pub mod require_to_throw_message;
    pub mod require_top_level_describe;
    pub mod valid_describe_callback;
    pub mod valid_expect;
    pub mod valid_expect_in_promise;
    pub mod valid_title;
    pub mod warn_todo;
}

/// <https://github.com/eslint-community/eslint-plugin-n>
pub(crate) mod node {
    pub mod callback_return;
    pub mod exports_style;
    pub mod global_require;
    pub mod handle_callback_err;
    pub mod no_exports_assign;
    pub mod no_mixed_requires;
    pub mod no_new_require;
    pub mod no_path_concat;
    pub mod no_process_env;
    pub mod no_sync;
    pub mod no_top_level_await;
}

/// <https://github.com/vuejs/eslint-plugin-vue>
pub(crate) mod vue {
    pub mod component_definition_name_casing;
    pub mod define_emits_declaration;
    pub mod define_props_declaration;
    pub mod define_props_destructuring;
    pub mod max_props;
    pub mod next_tick_style;
    pub mod no_arrow_functions_in_watch;
    pub mod no_async_in_computed_properties;
    pub mod no_computed_properties_in_data;
    pub mod no_deprecated_data_object_declaration;
    pub mod no_deprecated_delete_set;
    pub mod no_deprecated_destroyed_lifecycle;
    pub mod no_deprecated_events_api;
    pub mod no_deprecated_model_definition;
    pub mod no_deprecated_props_default_this;
    pub mod no_deprecated_vue_config_keycodes;
    pub mod no_dupe_keys;
    pub mod no_export_in_script_setup;
    pub mod no_expose_after_await;
    pub mod no_import_compiler_macros;
    pub mod no_lifecycle_after_await;
    pub mod no_multiple_slot_args;
    pub mod no_required_prop_with_default;
    pub mod no_reserved_component_names;
    pub mod no_reserved_keys;
    pub mod no_reserved_props;
    pub mod no_shared_component_data;
    pub mod no_side_effects_in_computed_properties;
    pub mod no_this_in_before_route_enter;
    pub mod no_watch_after_await;
    pub mod prefer_import_from_vue;
    pub mod prop_name_casing;
    pub mod require_default_export;
    pub mod require_default_prop;
    pub mod require_direct_export;
    pub mod require_prop_type_constructor;
    pub mod require_prop_types;
    pub mod require_render_return;
    pub mod require_slots_as_functions;
    pub mod require_typed_ref;
    pub mod return_in_computed_property;
    pub mod return_in_emits_validator;
    pub mod valid_define_emits;
    pub mod valid_define_options;
    pub mod valid_define_props;
    pub mod valid_next_tick;
}

pub(crate) mod shared;

// Re-export RuleEnum, RULES, and all rule type aliases from generated code
pub use crate::generated::rules_enum::*;

// Re-export types that were previously exported by the macro for backwards compatibility
pub use crate::{
    context::{ContextHost, LintContext},
    rule::{Rule, RuleCategory, RuleFixMeta, RuleMeta, RuleRunFunctionsImplemented, RuleRunner},
    utils::PossibleJestNode,
};
pub use oxc_semantic::AstTypesBitset;
