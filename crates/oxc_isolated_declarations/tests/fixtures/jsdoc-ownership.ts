/** Unreferenced */
const unused = 1;

/** Options */
export interface Options {
  /** Key */
  key: string;
  /** @internal */
  secret: string;
}

/** Service */
export class Service {
  private constructor(readonly options: {
    /** Timeout */
    timeout: number;
  }) {}

  /** Get result */
  get result(): {
    /** Value */
    value: number;
  } {
    throw 0;
  }
}

export namespace Public {
  /** Run */
  export function run(/** Input */ options: Options): void {
    /** Implementation */
    return;
  }
}

export const defaults = {
  /** Mode */
  mode: 1,
};
