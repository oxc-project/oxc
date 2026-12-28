import "reflect-metadata";
import fs = require("node:fs");

function dec() {}

@dec
class Reader {
  constructor(stream: fs.ReadStream) {}
}

expect(Reflect.getMetadata("design:paramtypes", Reader)).toEqual([require("node:fs").ReadStream]);
