/*
@internal
*/
class StripInternalClass {
  public test() {
    console.log("test");
  }
}

class StripInternalClassFields {
  /**
   * @internal
   */
  internalProperty: string = "internal";

  // @internal
  internalMethod(): void {}
}

/**
@internal
*/
function stripInternalFunction() {
  console.log("test");
}

export { stripInternalFunction, StripInternalClass, StripInternalClassFields };

/**
@internal
*/
export function stripInternalExportedFunction() {
  console.log("test");
}

/**
@internal*/
export const stripInternalExportedConst = "test";

/**
@internal*/
export interface StripInternalExportedInterface {}

export interface StripInternalInterfaceSignatures {
  /**
   * @internal
   */
  internalMethod(): void;
  /**
   * @internal
   */
  internalProperty: number;
  /**
   * @internal
   */
  new (): any;
}

export type StripInternalTypeSignatures = {
  /**
   * @internal
   */
  internalMethod(): void;
  /**
   * @internal
   */
  internalProperty: number;
  /**
   * @internal
   */
  new (): any;
};

export namespace StripInternalNamespaceInner {
  /**
   * @internal
   */
  export function internalFunction() {
    console.log("test");
  }
}

/**
 * @internal
 */
export namespace StripInternalNamespace {}

//@internal
export const strippedLineComment = 1;
/*@internal*/
export const strippedNothingAroundTag = 1;
/* @intern @internal */
export const strippedAfterPartialTag = 1;
/* a@b @@internal */
export const strippedAfterOtherAtSigns = 1;
/* é 日本語 @internal é */
export const strippedNonAscii = 1;
/** @internals */
export const strippedLongerTag = 1;
/** @internal */
/** @deprecated */
export const strippedFirstComment = 1;
/** @deprecated */
/** @internal */
export const strippedLastComment = 1;

/**/
export const keptEmptyComment = 1;
/* internal */
export const keptNoAtSign = 1;
/* @intern */
export const keptPartialTag = 1;
/* @ internal @Internal @é @*/
export const keptOtherAtSigns = 1;
