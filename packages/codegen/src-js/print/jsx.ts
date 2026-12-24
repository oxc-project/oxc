// JSX.
// Port of `gen.rs` JSX section.

import {
  startsOnNewLine,
  printExpressionComments,
  printBefore,
  endsWithLine,
  printLeading,
  printTrailing,
  printDangling,
} from "./comments.ts";
import { CAT_OTHER, CAT_REGEX_SLASH } from "./categories.ts";
import {
  write,
  writeNoLast,
  writeWithMap,
  writeWithMapEnd,
  writeWithMapNamedJSXNoLast,
  writeWithMapNoLast,
} from "./write.ts";
import { printExpression, printParenthesized } from "./expression.ts";
import { CTX_NONE } from "./operators.ts";
import { PREC_COMMA } from "./precedence.ts";
import { printTypeArguments } from "./typescript.ts";
import { throwUnknownNode } from "./types.ts";

import type { State } from "../state.ts";
import type * as ESTree from "../../../../npm/oxc-types/types.d.ts";

/**
 * Print a JSX element, its attributes and its children.
 *
 * An element with no closing element is self-closing and gets ` />`, which is also the only place
 * a space is required before the slash.
 *
 * @param node - JSX element
 * @param state - Printer state
 */
export function printJSXElement(node: ESTree.JSXElement, state: State): void {
  const { openingElement } = node;

  writeWithMapNoLast(state, "<", openingElement.start, openingElement.end, openingElement);
  printJSXElementName(openingElement.name, state);

  if (TS) printTypeArguments(openingElement.typeArguments, state);

  const { attributes } = openingElement;
  const { length } = attributes;
  let newLine = COMMENTS && endsWithLine(openingElement.name.comment?.trailing);
  for (let i = 0; i < length; i++) {
    if (!newLine) writeNoLast(state, " ");
    const attribute = attributes[i];
    if (COMMENTS && attribute.comment) printLeading(attribute.comment, state);
    if (attribute.type === "JSXSpreadAttribute") {
      if (COMMENTS && attribute.comment?.dangling.length) {
        writeWithMap(state, "{", CAT_OTHER, attribute.start, attribute.end, attribute);
        printBefore(attribute.comment.dangling, state);
        write(state, "...", CAT_OTHER);
      } else writeWithMap(state, "{...", CAT_OTHER, attribute.start, attribute.end, attribute);
      printJSXExpression(attribute.argument, state);
      writeWithMapEnd(state, "}", CAT_OTHER, attribute.start, attribute.end, attribute);
    } else {
      printJSXAttribute(attribute, state);
    }
    if (COMMENTS && attribute.comment) printTrailing(attribute.comment.trailing, state);
    newLine = COMMENTS && endsWithLine(attribute.comment?.trailing);
  }

  const { closingElement } = node;
  if (closingElement == null) {
    if (COMMENTS && openingElement.comment?.dangling.length) {
      write(state, newLine ? "/" : " /", CAT_REGEX_SLASH);
      printJSXSeparator(openingElement.comment, state);
      write(state, ">", CAT_OTHER);
    } else write(state, newLine ? "/>" : " />", CAT_OTHER);
    return;
  }

  writeNoLast(state, ">");

  const { children } = node;
  const childCount = children.length;
  for (let i = 0; i < childCount; i++) {
    printJSXChild(children[i], state);
  }

  if (COMMENTS && closingElement.comment?.dangling.length) {
    writeWithMapNoLast(state, "<", closingElement.start, closingElement.end, closingElement);
    printJSXSeparator(closingElement.comment, state);
    writeNoLast(state, "/");
  } else writeWithMapNoLast(state, "</", closingElement.start, closingElement.end, closingElement);
  printJSXElementName(closingElement.name, state);
  write(state, ">", CAT_OTHER);
}

/**
 * Print the name in an opening or closing tag - a name, a namespaced name, a member chain, or `this`.
 *
 * @param node - JSX element name, or `this`
 * @param state - Printer state
 */
function printJSXElementName(
  node: ESTree.JSXElementName | ESTree.ThisExpression,
  state: State,
): void {
  if (COMMENTS && node.comment?.leading.length) {
    writeNoLast(state, " ");
    printLeading(node.comment, state);
  }
  switch (node.type) {
    case "JSXIdentifier":
      writeWithMapNamedJSXNoLast(state, node.name, node.start, node.end, node);
      break;
    case "JSXMemberExpression":
      printJSXElementName(node.object, state);
      writeNoLast(state, ".");
      printJSXElementName(node.property, state);
      break;
    case "JSXNamespacedName":
      printJSXElementName(node.namespace, state);
      writeNoLast(state, ":");
      printJSXElementName(node.name, state);
      break;
    case "ThisExpression":
      writeWithMapNoLast(state, "this", node.start, node.end, node);
      break;
    default:
      throwUnknownNode(node, "JSX name");
  }
  if (COMMENTS && node.comment) printTrailing(node.comment.trailing, state);
}

/**
 * Print one attribute, with its value where it has one - a bare attribute is `true`.
 *
 * @param node - JSX attribute
 * @param state - Printer state
 */
function printJSXAttribute(node: ESTree.JSXAttribute, state: State): void {
  printJSXElementName(node.name, state);

  const { value } = node;
  if (value != null) {
    writeNoLast(state, "=");
    if (COMMENTS && value.comment?.leading.length) {
      writeNoLast(state, " ");
      printLeading(value.comment, state);
    }
    printJSXAttributeValue(value, state);
    if (COMMENTS && value.comment) printTrailing(value.comment.trailing, state);
  }
}

/**
 * Print an attribute's value.
 *
 * A string value is printed from its raw text, not through the string escaper, because JSX attribute strings
 * have no escape sequences - the quote is picked to suit the contents instead.
 *
 * @param node - JSX attribute value
 * @param state - Printer state
 */
function printJSXAttributeValue(node: ESTree.JSXAttributeValue, state: State): void {
  switch (node.type) {
    case "Literal": {
      // JSX strings have no escape sequences and HTML entities are not decoded by parser at present.
      // Print the raw source text (matching Oxc), choosing only the quote.
      //
      // Once HTML entities are decoded (which they should be), this check stops being enough -
      // `<Foo bar="'&quot;" />` decodes to a value holding both quote characters, which no choice
      // of quote mark can contain, so the text will have to be escaped.
      // The cases in `test/print.test.ts` pin the current output, so they will fail the moment
      // the parser starts decoding, rather than the change slipping through here unnoticed.
      const { raw } = node;
      const text = raw != null ? raw.slice(1, -1) : String(node.value);

      const quote = text.includes('"') ? "'" : '"';
      writeNoLast(state, quote);
      writeNoLast(state, text);
      writeNoLast(state, quote);
      break;
    }
    case "JSXExpressionContainer":
      printJSXExpressionContainer(node, state);
      break;
    case "JSXElement":
      printJSXElement(node, state);
      break;
    case "JSXFragment":
      printJSXFragment(node, state);
      break;
    default:
      throwUnknownNode(node, "JSX attribute value");
  }
}

/**
 * Print a `{ … }` container, which may hold nothing but a comment.
 *
 * @param node - JSX expression container
 * @param state - Printer state
 */
function printJSXExpressionContainer(node: ESTree.JSXExpressionContainer, state: State): void {
  write(state, "{", CAT_OTHER);

  if (node.expression.type !== "JSXEmptyExpression") {
    printJSXExpression(node.expression, state);
  } else if (COMMENTS && node.expression.comment) {
    printDangling(node.expression.comment.dangling, state, false, false);
  }

  // `}` needs no category. What follows it in either caller context (attribute value, child)
  // is punctuation or JSX text, none of which needs separating from it, and nothing reads
  // `last` before the next real write.
  writeNoLast(state, "}");
}

/**
 * Print a `<>...</>` fragment.
 *
 * @param node - JSX fragment
 * @param state - Printer state
 */
export function printJSXFragment(node: ESTree.JSXFragment, state: State): void {
  if (COMMENTS && node.openingFragment.comment?.dangling.length) {
    writeWithMapNoLast(
      state,
      "<",
      node.openingFragment.start,
      node.openingFragment.end,
      node.openingFragment,
    );
    printJSXSeparator(node.openingFragment.comment, state);
    writeNoLast(state, ">");
  } else {
    writeWithMapNoLast(
      state,
      "<>",
      node.openingFragment.start,
      node.openingFragment.end,
      node.openingFragment,
    );
  }

  const { children } = node;
  const { length } = children;
  for (let i = 0; i < length; i++) {
    printJSXChild(children[i], state);
  }

  if (COMMENTS && node.closingFragment.comment?.dangling.length) {
    writeWithMapNoLast(
      state,
      "</",
      node.closingFragment.start,
      node.closingFragment.end,
      node.closingFragment,
    );
    printJSXSeparator(node.closingFragment.comment, state);
    write(state, ">", CAT_OTHER);
  } else {
    writeWithMap(
      state,
      "</>",
      CAT_OTHER,
      node.closingFragment.start,
      node.closingFragment.end,
      node.closingFragment,
    );
  }
}

/**
 * Print one child of an element or fragment.
 *
 * Text is written from its raw source, since whitespace between elements is significant
 * and any entities in it must survive untouched.
 *
 * @param node - JSX child
 * @param state - Printer state
 */
function printJSXChild(node: ESTree.JSXChild, state: State): void {
  switch (node.type) {
    case "JSXText":
      writeWithMapNoLast(
        state,
        node.raw != null ? node.raw : node.value,
        node.start,
        node.end,
        node,
      );
      break;
    case "JSXExpressionContainer":
      printJSXExpressionContainer(node, state);
      break;
    case "JSXElement":
      printJSXElement(node, state);
      break;
    case "JSXFragment":
      printJSXFragment(node, state);
      break;
    case "JSXSpreadChild":
      if (COMMENTS && node.comment?.dangling.length) {
        write(state, "{", CAT_OTHER);
        printJSXSeparator(node.comment, state);
        write(state, "...", CAT_OTHER);
      } else write(state, "{...", CAT_OTHER);
      printJSXExpression(node.expression, state);
      writeNoLast(state, "}");
      break;
    default:
      throwUnknownNode(node, "JSX child");
  }
}

function printJSXExpression(node: ESTree.Expression, state: State): void {
  if (COMMENTS && node.comment !== undefined) {
    if (node.type === "SequenceExpression" && node.comment?.leading.length) {
      printParenthesized(node, state);
      return;
    }
    printExpressionComments(node, state);
  }
  printExpression(node, state, PREC_COMMA, CTX_NONE);
}

function printJSXSeparator(comments: ESTree.Comments, state: State): void {
  if (!startsOnNewLine(comments.dangling[0], state)) writeNoLast(state, " ");
  printBefore(comments.dangling, state);
}
