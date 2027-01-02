import { printLeading, printTrailing } from "./comments.ts";
import { writeWithMapNamed } from "./write.ts";

import type { State } from "../state.ts";
import type * as ESTree from "../../../../npm/oxc-types/types.d.ts";

type Identifier =
  | ESTree.IdentifierName
  | ESTree.IdentifierReference
  | ESTree.BindingIdentifier
  | ESTree.LabelIdentifier;

export function printIdentifier(node: Identifier, state: State): void {
  if (COMMENTS && node.comment) printLeading(node.comment, state);
  writeWithMapNamed(state, node.name, node.start, node.end, node);
  if (COMMENTS && node.comment) printTrailing(node.comment.trailing, state);
}
