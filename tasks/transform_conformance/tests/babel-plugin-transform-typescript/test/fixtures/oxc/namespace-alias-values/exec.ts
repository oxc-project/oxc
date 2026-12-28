namespace Types { export interface T {} }
namespace Values { export const answer = 42; }

namespace API {
  export import Alias = Types.T;
  export import Live = Values.answer;
}

expect(API).toEqual({ Live: 42 });
