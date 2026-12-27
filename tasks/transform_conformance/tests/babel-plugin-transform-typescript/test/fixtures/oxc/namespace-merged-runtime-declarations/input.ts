namespace Widget {
  export interface Options {}
}
class Widget {}
namespace Widget {
  export const version = 1;
}

function parse(value: string): void;
function parse(value: unknown) {}
namespace parse {
  export const version = 1;
}

declare function lookup(): void;
namespace lookup {
  export const version = 1;
}
lookup();
