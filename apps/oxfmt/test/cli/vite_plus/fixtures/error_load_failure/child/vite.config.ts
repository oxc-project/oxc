// `fmt` uses an imported value, so Vite+ cannot read it statically and must evaluate the import
import { semi } from "non-existent-module";

export default {
  fmt: {
    semi,
  },
};
