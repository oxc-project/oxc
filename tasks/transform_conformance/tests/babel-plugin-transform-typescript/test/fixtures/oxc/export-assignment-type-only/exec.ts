const module = { exports: 42 };
namespace Types { export interface Shape {} }
import Shape = Types.Shape;
export = Shape;
expect(module.exports).toBe(42);
