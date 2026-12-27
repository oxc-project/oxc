export class Component {
  constructor(
    /**
     * The component definition.
     */
    private _def: string,
    private _props: object = {},
  ) {}
}

export class PlainParameter {
  constructor(
    /** Initial properties. */
    props: object,
  ) {}
}

export class PrivateConstructor {
  private constructor(
    /** The component definition. */
    readonly def: string,
  ) {}
}
