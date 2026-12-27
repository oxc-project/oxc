namespace Types {
  export namespace Inner {
    export interface T {}
  }
}

export import Direct = Types;
export import Qualified = Types.Inner.T;
export import Chained = Alias.T;
import Alias = Types.Inner;
export { Direct as Renamed };
export default Qualified;
