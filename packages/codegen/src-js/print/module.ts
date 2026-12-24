// Modules.

import { printIdentifier } from "./identifier.ts";
import {
  printBefore,
  endsWithLine,
  hasOuterComments,
  printLeading,
  printTrailing,
} from "./comments.ts";
import { CAT_IDENT, CAT_OTHER, CAT_START_OF_DEFAULT_EXPORT } from "./categories.ts";
import { write, writeIdent, writeNoLast, writeWithMap } from "./write.ts";
import { printClass } from "./class.ts";
import { printExpression } from "./expression.ts";
import { printFunction } from "./function.ts";
import { printSpaceBeforeIdentifier } from "./space.ts";
import { printIndent } from "./indent.ts";
import { CTX_NONE } from "./operators.ts";
import { PREC_COMMA } from "./precedence.ts";
import { printVariableDeclaration } from "./statement.ts";
import { printString } from "./string.ts";
import {
  printTSEnumDeclaration,
  printTSImportEqualsDeclaration,
  printTSInterfaceDeclaration,
  printTSModuleDeclaration,
  printTSTypeAliasDeclaration,
} from "./typescript.ts";
import { throwUnknownNode } from "./types.ts";

import type { State } from "../state.ts";
import type { UnhandledNodes } from "./types.ts";
import type * as ESTree from "../../../../npm/oxc-types/types.d.ts";

/**
 * Print an `import` statement, in any of its forms.
 *
 * Default, namespace and named specifiers can be combined, and the named ones are the only kind in
 * braces, so the braces are opened and closed around a run rather than around the whole list.
 *
 * @param node - Import declaration
 * @param state - Printer state
 */
export function printImportDeclaration(node: ESTree.ImportDeclaration, state: State): void {
  printIndent(state);

  printSpaceBeforeIdentifier(state);
  writeWithMap(state, "import", CAT_IDENT, node.start, node.end, node);

  if (TS && node.importKind === "type") writeIdent(state, " type");

  if (node.phase != null) {
    writeNoLast(state, " ");
    writeIdent(state, node.phase);
  }

  const { specifiers } = node;
  const { length } = specifiers;
  if (length === 0) {
    // `import "source";`
    write(state, " ", CAT_OTHER);
    printModuleString(node.source, state);
    printImportAttributes(node.attributes, state, COMMENTS ? node.comment : undefined);
    write(state, ";\n", CAT_OTHER);
    return;
  }

  let inBlock = false;
  for (let i = 0; i < length; i++) {
    const specifier = specifiers[i];
    switch (specifier.type) {
      case "ImportDefaultSpecifier":
        if (inBlock) {
          write(state, " },", CAT_OTHER);
          inBlock = false;
        } else if (i === 0) {
          write(state, " ", CAT_OTHER);
        } else {
          write(state, ", ", CAT_OTHER);
        }

        printSpaceBeforeIdentifier(state);
        if (COMMENTS && specifier.comment) printLeading(specifier.comment, state);
        printIdentifier(specifier.local, state);

        break;
      case "ImportNamespaceSpecifier":
        if (inBlock) {
          write(state, " },", CAT_OTHER);
          inBlock = false;
        } else if (i === 0) {
          write(state, " ", CAT_OTHER);
        } else {
          write(state, ", ", CAT_OTHER);
        }

        if (COMMENTS && specifier.comment) printLeading(specifier.comment, state);
        write(state, "*", CAT_OTHER);
        if (COMMENTS && specifier.comment) printTrailing(specifier.comment.dangling, state);
        write(state, " as ", CAT_OTHER);
        printIdentifier(specifier.local, state);
        break;
      default: {
        // ImportSpecifier
        if (inBlock) {
          write(state, ", ", CAT_OTHER);
        } else {
          if (i !== 0) {
            write(state, ",", CAT_OTHER);
          }
          inBlock = true;
          write(state, " { ", CAT_OTHER);
        }

        if (COMMENTS && specifier.comment) printLeading(specifier.comment, state);
        if (TS && specifier.importKind === "type") write(state, "type ", CAT_OTHER);

        const { imported, local } = specifier;
        if (
          imported.type === "Literal"
          && imported.value === local.name
          && (!COMMENTS || (!hasOuterComments(imported) && !hasOuterComments(local)))
        ) {
          printSpaceBeforeIdentifier(state);
          printIdentifier(local, state);
          break;
        }
        const importedName = moduleExportName(imported, state);
        if (
          importedName !== local.name
          || (COMMENTS && (hasOuterComments(local) || hasOuterComments(imported)))
        ) {
          write(
            state,
            COMMENTS && endsWithLine(imported.comment?.trailing) ? "as " : " as ",
            CAT_OTHER,
          );
          printIdentifier(local, state);
        }
        break;
      }
    }
    if (COMMENTS && specifier.comment) printTrailing(specifier.comment.trailing, state);
  }

  if (!COMMENTS || !endsWithLine(specifiers[length - 1].comment?.trailing)) writeNoLast(state, " ");
  write(state, inBlock ? "} from " : "from ", CAT_OTHER);
  printModuleString(node.source, state);
  printImportAttributes(node.attributes, state, COMMENTS ? node.comment : undefined);
  write(state, ";\n", CAT_OTHER);
}

/**
 * Print a `with { … }` clause, and nothing at all when there are no attributes.
 *
 * An empty clause is written where the AST says the source had one, since `with {}`
 * and no clause are different programs.
 *
 * @param attributes - Import attributes, or `null` / `undefined` if there is no `with` clause
 * @param state - Printer state
 */
function printImportAttributes(
  attributes: ESTree.ImportAttribute[] | null | undefined,
  state: State,
  comments: ESTree.Comments | null | undefined,
): void {
  if (attributes == null) return;

  const { length } = attributes;
  if (length === 0) return;

  // ESTree omits the `WithClause` wrapper. The Rust reference normalizes its mapping anchor
  // to the first attribute, which is the first location both representations carry.
  writeNoLast(state, " ");
  writeWithMap(state, "with ", CAT_OTHER, attributes[0].start, attributes[0].end, attributes[0]);
  if (COMMENTS && comments) printBefore(comments.dangling, state);
  write(state, "{ ", CAT_OTHER);

  for (let i = 0; i < length; i++) {
    if (i > 0) write(state, ", ", CAT_OTHER);

    const attribute = attributes[i];
    if (COMMENTS && attribute.comment) printLeading(attribute.comment, state);
    const { key } = attribute;
    if (key.type === "Identifier") {
      if (COMMENTS && key.comment) printLeading(key.comment, state);
      writeIdent(state, key.name);
      if (COMMENTS && key.comment) printTrailing(key.comment.trailing, state);
    } else {
      printModuleString(key, state);
    }

    write(state, ": ", CAT_OTHER);

    printModuleString(attribute.value, state);
    if (COMMENTS && attribute.comment) printTrailing(attribute.comment.trailing, state);
  }

  write(
    state,
    COMMENTS && endsWithLine(attributes[length - 1].comment?.trailing) ? "}" : " }",
    CAT_OTHER,
  );
}

/**
 * Print the name on one side of an import or export specifier, and return it.
 *
 * The name comes back because the caller compares the two sides to decide whether an `as` clause
 * is needed at all, and it is cheaper to return it than to work it out twice.
 *
 * @param node - Module export name
 * @param state - Printer state
 * @returns The name printed
 */
function moduleExportName(node: ESTree.ModuleExportName, state: State): string {
  if (node.type === "Identifier") {
    printSpaceBeforeIdentifier(state);
    printIdentifier(node, state);
    return node.name;
  }

  printModuleString(node, state);
  return node.value;
}

/**
 * Print an `export` statement which names what it exports, whether that is a declaration,
 * a list of specifiers, or a list re-exported from another module.
 *
 * @param node - Export named declaration
 * @param state - Printer state
 */
export function printExportNamedDeclaration(
  node: ESTree.ExportNamedDeclaration,
  state: State,
): void {
  printIndent(state);

  writeWithMap(state, "export ", CAT_OTHER, node.start, node.end, node);

  const { declaration } = node;
  if (declaration != null) {
    if (COMMENTS && declaration.comment) printLeading(declaration.comment, state);
    switch (declaration.type) {
      case "VariableDeclaration":
        printVariableDeclaration(declaration, state, CTX_NONE);
        write(state, ";\n", CAT_OTHER);
        break;
      case "FunctionDeclaration":
      /* IF TS */
      case "TSDeclareFunction":
        /* END_IF */
        printFunction(declaration, state);
        write(state, "\n", CAT_OTHER);
        break;
      case "ClassDeclaration":
        printClass(declaration, state);
        write(state, "\n", CAT_OTHER);
        break;
      /* IF TS */
      case "TSModuleDeclaration":
        printTSModuleDeclaration(declaration, state);
        write(state, "\n", CAT_OTHER);
        break;
      case "TSInterfaceDeclaration":
        printTSInterfaceDeclaration(declaration, state);
        write(state, "\n", CAT_OTHER);
        break;
      case "TSEnumDeclaration":
        printTSEnumDeclaration(declaration, state);
        write(state, "\n", CAT_OTHER);
        break;
      case "TSTypeAliasDeclaration":
        printTSTypeAliasDeclaration(declaration, state);
        write(state, ";\n", CAT_OTHER);
        break;
      case "TSImportEqualsDeclaration":
        printTSImportEqualsDeclaration(declaration, state);
        write(state, ";\n", CAT_OTHER);
        break;
      /* END_IF */
      default:
        throwUnknownNode(
          declaration as Exclude<
            UnhandledNodes<typeof declaration, typeof declaration.type>,
            // Expressions, which are never declarations - `export default function () {}`
            // and `export default class {}` are `ExportDefaultDeclaration`s, not handled here
            | (ESTree.Function & { type: "FunctionExpression" })
            | (ESTree.Class & { type: "ClassExpression" })
            // Only ever the `value` of a method with no body, never a declaration
            | (ESTree.Function & { type: "TSEmptyBodyFunctionExpression" })
          >,
          "export declaration",
        );
    }
    return;
  }

  if (TS && node.exportKind === "type") write(state, "type ", CAT_OTHER);

  write(state, "{", CAT_OTHER);

  const { specifiers } = node;
  const { length } = specifiers;
  if (length > 0) {
    write(state, " ", CAT_OTHER);
    for (let i = 0; i < length; i++) {
      if (i > 0) write(state, ", ", CAT_OTHER);
      const specifier = specifiers[i];
      if (COMMENTS && specifier.comment) printLeading(specifier.comment, state);
      if (TS && specifier.exportKind === "type") {
        write(state, "type ", CAT_OTHER);
      }
      const localName = moduleExportName(specifier.local, state);
      const exportedName =
        specifier.exported.type === "Identifier"
          ? specifier.exported.name
          : specifier.exported.value;
      if (
        localName !== exportedName
        || (COMMENTS && (hasOuterComments(specifier.exported) || hasOuterComments(specifier.local)))
      ) {
        write(
          state,
          COMMENTS && endsWithLine(specifier.local.comment?.trailing) ? "as " : " as ",
          CAT_OTHER,
        );
        moduleExportName(specifier.exported, state);
      }
      if (COMMENTS && specifier.comment) printTrailing(specifier.comment.trailing, state);
    }
    write(state, " ", CAT_OTHER);
  }

  if (COMMENTS && node.comment?.dangling.length) {
    printTrailing(node.comment.dangling, state);
    if (!endsWithLine(node.comment.dangling)) write(state, " ", CAT_OTHER);
  }
  write(state, "}", CAT_OTHER);

  if (node.source != null) {
    write(state, " from ", CAT_OTHER);
    printModuleString(node.source, state);
    printImportAttributes(node.attributes, state, COMMENTS ? node.comment : undefined);
  }

  write(state, ";\n", CAT_OTHER);
}

/**
 * Print `export * from "…"`, with the `as name` form where the AST has one.
 *
 * @param node - Export all declaration
 * @param state - Printer state
 */
export function printExportAllDeclaration(node: ESTree.ExportAllDeclaration, state: State): void {
  printIndent(state);

  writeWithMap(
    state,
    TS && node.exportKind === "type" ? "export type *" : "export *",
    CAT_OTHER,
    node.start,
    node.end,
    node,
  );

  if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
  if (node.exported != null) {
    write(state, " as ", CAT_OTHER);
    moduleExportName(node.exported, state);
  }

  write(state, " from ", CAT_OTHER);
  printModuleString(node.source, state);
  printImportAttributes(node.attributes, state, COMMENTS ? node.comment : undefined);
  write(state, ";\n", CAT_OTHER);
}

/**
 * Print `export default ...`.
 *
 * The output position is recorded before the value is printed, so that a function or class expression
 * starting there knows to parenthesize itself.
 *
 * @param node - Export default declaration
 * @param state - Printer state
 */
export function printExportDefaultDeclaration(
  node: ESTree.ExportDefaultDeclaration,
  state: State,
): void {
  printIndent(state);

  writeWithMap(state, "export default ", CAT_OTHER, node.start, node.end, node);

  const { declaration } = node;
  switch (declaration.type) {
    case "FunctionDeclaration":
    /* IF TS */
    case "TSDeclareFunction":
      /* END_IF */
      if (COMMENTS && declaration.comment) printLeading(declaration.comment, state);
      printFunction(declaration, state);
      write(state, "\n", CAT_OTHER);
      break;
    case "ClassDeclaration":
      if (COMMENTS && declaration.comment) printLeading(declaration.comment, state);
      printClass(declaration, state);
      write(state, "\n", CAT_OTHER);
      break;
    /* IF TS */
    case "TSInterfaceDeclaration":
      if (COMMENTS && declaration.comment) printLeading(declaration.comment, state);
      printTSInterfaceDeclaration(declaration, state);
      write(state, "\n", CAT_OTHER);
      break;
    /* END_IF */
    default:
      state.last = CAT_START_OF_DEFAULT_EXPORT;
      printExpression(declaration, state, PREC_COMMA, CTX_NONE);
      write(state, ";\n", CAT_OTHER);
      break;
  }
}

function printModuleString(node: ESTree.StringLiteral, state: State): void {
  if (COMMENTS && node.comment) printLeading(node.comment, state);
  printString(state, node.value, node.start, node.end, node);
  if (COMMENTS && node.comment) printTrailing(node.comment.trailing, state);
}
