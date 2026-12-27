import fs = require("node:fs");
import Stream = fs.ReadStream;
import Unused = fs.WriteStream;
import type Types = require("./types");

@dec
class Reader {
  constructor(stream: Stream, options: Types.Options) {}
}

import Local = Types.Local;
class Local {}
class Consumer {
  @dec value!: Local;
}
