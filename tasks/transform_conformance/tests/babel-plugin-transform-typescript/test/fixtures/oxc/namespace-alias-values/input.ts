namespace Values {}
namespace Values {
  export const answer = 42;
}

namespace Outer {
  namespace Empty {}
  namespace Types { export interface T {} }
  export import Direct = Empty;
  export import Qualified = Types.T;
  export import Live = Values.answer;
}
export import Kept = Values;
