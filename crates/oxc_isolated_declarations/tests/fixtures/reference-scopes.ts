import {
  TypeInScope,
  ValueInScope,
  MergedFlags,
  ReferencedOutside,
  Nested,
  UnusedParameter,
  UnusedParameterInNestedScope,
  UnusedType,
  UnusedNamespace,
} from "mod";

export type EmptyScopes = () => () => {};

export type ValueInScopeOnly = (ValueInScope: ValueInScope) => typeof ValueInScope;

export type ParameterInScope = (UnusedParameter: 1) => typeof UnusedParameter;
export type ParameterInParentScope = (
  UnusedParameterInNestedScope: 1,
) => () => typeof UnusedParameterInNestedScope;

export type ResolvedInOneScope = [
  (ReferencedOutside: 1) => typeof ReferencedOutside,
  () => typeof ReferencedOutside,
];
export type NestedScopes = (a: () => (b: () => Nested) => void) => void;

export namespace Namespace {
  type TypeInScope = 1;
  export type Type = TypeInScope;
  export const value: typeof TypeInScope = null!;

  type MergedFlags = 1;
  export type MergedFlagsFromNestedScope = [MergedFlags, () => typeof MergedFlags];

  type UnusedType = 1;
  export type TypeFromNestedScope = () => UnusedType;

  namespace UnusedNamespace {
    export type Type = 1;
  }
  export type TypeAndValueFromNestedScope = () => [UnusedNamespace, typeof UnusedNamespace];
}
