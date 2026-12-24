// TypeScript (port of `gen.rs` TS sections).

import { printIdentifier } from "./identifier.ts";
import {
  getComments,
  containsLineBreak,
  hasPending,
  printAfterToken,
  splitComments,
  printLeading,
  printTrailing,
  printDangling,
  endsWithLine,
  printStandalone,
  printBefore,
} from "./comments.ts";
import { debugAssert, typeAssertIs } from "../asserts.ts";
import {
  CAT_CLOSE_BRACKET,
  CAT_IDENT,
  CAT_LT,
  CAT_OP_LT_THEN_UN_NOT,
  CAT_OP_UN_NOT,
  CAT_OTHER,
  CAT_QUESTION,
} from "./categories.ts";
import {
  debugAssertLastFresh,
  markMapAtStartOffset,
  write,
  writeIdent,
  writeNoLast,
  writeWithMap,
  writeWithMapEnd,
  writeWithMapNamedPrivate,
  writeWithMapNoLast,
} from "./write.ts";
import { printExpression } from "./expression.ts";
import { printParenParams, printParenParamsArrow } from "./function.ts";
import { printSpaceBeforeIdentifier } from "./space.ts";
import { printIndent } from "./indent.ts";
import { printLiteral } from "./literal.ts";
import { CTX_NONE, CTX_TYPESCRIPT } from "./operators.ts";
import {
  PREC_CALL,
  PREC_COMMA,
  PREC_COMPARE,
  PREC_EXPONENTIATION,
  PREC_LOWEST,
  PREC_PREFIX,
} from "./precedence.ts";
import { printDirectivesAndStatements } from "./statement.ts";
import { printString } from "./string.ts";
import { throwUnknownNode } from "./types.ts";

import type { State } from "../state.ts";
import type * as ESTree from "../../../../npm/oxc-types/types.d.ts";

/**
 * `as` and `satisfies` differ only in the keyword, so one function covers the pair and takes it from `node.type`.
 *
 * The operand prints at `PREC_EXPONENTIATION`, which leaves a unary operand unwrapped while still parenthesizing
 * anything looser, and the whole expression is wrapped once the surrounding precedence reaches `PREC_COMPARE`,
 * which is where `as` binds.
 *
 * @param node - TS `as` or `satisfies` expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
export function printTSAsOrSatisfiesExpression(
  node: ESTree.TSAsExpression | ESTree.TSSatisfiesExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_COMPARE;
  if (wrap) write(state, "(", CAT_OTHER);

  printTSPostfixOperand(node, state, PREC_EXPONENTIATION, ctx);
  write(state, node.type === "TSAsExpression" ? " as " : " satisfies ", CAT_OTHER);

  const { typeAnnotation } = node;
  const wrapType = endsWithAssertsReference(typeAnnotation, typeAnnotation.type);
  if (wrapType) write(state, "(", CAT_OTHER);
  printTSType(typeAnnotation, state);
  if (wrapType) write(state, ")", CAT_CLOSE_BRACKET);
  if (COMMENTS && wrap && node.comment) printTrailing(node.comment.trailing, state);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * Dispatcher for type nodes. Also accepts tuple elements and qualified names, handing those to `printTSTupleElement`
 * and `printTSTypeName`, so a caller holding a field of either wider type needs no dispatch of its own.
 *
 * Keyword types are written as identifiers so a preceding keyword such as `extends` keeps its space.
 * A node type with no arm throws, rather than an unsupported AST printing silently wrong output.
 *
 * A prefix `TSJSDocNullableType` spaces itself off a preceding `?`, as `?` followed by `?T`
 * would otherwise merge into `??`.
 *
 * @param node - TS type
 * @param state - Printer state
 */
function printTSType(node: ESTree.TSTupleElement | ESTree.TSQualifiedName, state: State): void {
  if (COMMENTS && node.comment) {
    if (node.type === "TSUnionType" || node.type === "TSIntersectionType") {
      printTypeMemberComments(node.comment.leading, node.types[0], state);
    } else printLeading(node.comment, state);
  }
  switch (node.type) {
    case "TSTypeReference":
      printTSTypeName(node.typeName, state);
      printTypeArguments(node.typeArguments, state);
      break;
    case "TSStringKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "string");
      break;
    case "TSNumberKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "number");
      break;
    case "TSBooleanKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "boolean");
      break;
    case "TSAnyKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "any");
      break;
    case "TSVoidKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "void");
      break;
    case "TSUnknownKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "unknown");
      break;
    case "TSNeverKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "never");
      break;
    case "TSUndefinedKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "undefined");
      break;
    case "TSNullKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "null");
      break;
    case "TSObjectKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "object");
      break;
    case "TSSymbolKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "symbol");
      break;
    case "TSBigIntKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "bigint");
      break;
    case "TSIntrinsicKeyword":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "intrinsic");
      break;
    case "TSThisType":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "this");
      break;
    case "TSLiteralType":
      printTSLiteral(node.literal, state);
      break;
    case "TSUnionType":
      printTSUnionType(node, state);
      break;
    case "TSIntersectionType":
      printTSIntersectionType(node, state);
      break;
    case "TSArrayType": {
      const wrap = parenthesizeTypeOfPostfixType(node.elementType);
      if (wrap) write(state, "(", CAT_OTHER);
      printTSType(node.elementType, state);
      if (wrap) writeNoLast(state, ")");
      if (COMMENTS && node.comment?.dangling.length) {
        write(state, "[", CAT_OTHER);
        printDangling(node.comment.dangling, state);
        write(state, "]", CAT_CLOSE_BRACKET);
      } else write(state, "[]", CAT_CLOSE_BRACKET);
      break;
    }
    case "TSTypeLiteral":
      printTSTypeLiteral(node, state);
      break;
    case "TSFunctionType":
      printTSFunctionType(node, state);
      break;
    case "TSConstructorType":
      if (node.abstract) write(state, "abstract ", CAT_OTHER);
      if (COMMENTS && node.abstract && node.comment && !node.typeParameters) {
        printBefore(node.comment.dangling, state, true);
      }
      write(state, "new ", CAT_OTHER);
      printTSFunctionType(node, state);
      break;
    case "TSTupleType": {
      write(state, "[", CAT_OTHER);
      const { elementTypes } = node;
      const { length } = elementTypes;
      const dangling = COMMENTS ? node.comment?.dangling : undefined;
      if (COMMENTS && dangling?.length && length > 0) {
        write(state, "\n", CAT_OTHER);
        state.indentLevel++;
        for (const element of elementTypes) {
          printIndent(state);
          if (element.comment) printLeading(element.comment, state, true);
          printTSTupleElement(element, state);
          write(state, ",\n", CAT_OTHER);
          printStandalone(element.comment?.trailing, state);
        }
        printStandalone(dangling, state);
        state.indentLevel--;
        printIndent(state);
      } else {
        for (let i = 0; i < length; i++) {
          if (i > 0) write(state, ", ", CAT_OTHER);
          const element = elementTypes[i];
          if (COMMENTS && element.comment) printLeading(element.comment, state);
          printTSTupleElement(element, state);
          if (COMMENTS && element.comment) printTrailing(element.comment.trailing, state);
        }
        if (COMMENTS && dangling) printDangling(dangling, state);
      }
      write(state, "]", CAT_CLOSE_BRACKET);
      break;
    }
    case "TSConditionalType":
      printTSConditionalType(node, state);
      break;
    case "TSInferType":
      printTSInferType(node, state);
      break;
    case "TSIndexedAccessType": {
      const wrap = parenthesizeTypeOfPostfixType(node.objectType);
      if (wrap) write(state, "(", CAT_OTHER);
      printTSType(node.objectType, state);
      if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
      write(state, "[", CAT_OTHER);
      printTSType(node.indexType, state);
      write(state, "]", CAT_CLOSE_BRACKET);
      break;
    }
    case "TSMappedType":
      printTSMappedType(node, state);
      break;
    case "TSTypeOperator":
      printTSTypeOperator(node, state);
      break;
    case "TSTypePredicate":
      printTSTypePredicate(node, state);
      break;
    case "TSTypeQuery":
      write(state, "typeof ", CAT_OTHER);
      printTSTypeQueryExprName(node.exprName, state);
      printTypeArguments(node.typeArguments, state);
      break;
    case "TSImportType":
      printTSImportType(node, state);
      break;
    case "TSTemplateLiteralType": {
      writeNoLast(state, "`");
      const { quasis, types } = node;
      const { length } = quasis;
      for (let i = 0; i < length; i++) {
        if (i !== 0) {
          write(state, "${", CAT_OTHER);
          printTSType(types[i - 1], state);
          writeNoLast(state, "}");
        }
        writeNoLast(state, quasis[i].value.raw);
      }
      write(state, "`", CAT_OTHER);
      break;
    }
    case "TSParenthesizedType":
      write(state, "(", CAT_OTHER);
      printTSType(node.typeAnnotation, state);
      write(state, ")", CAT_CLOSE_BRACKET);
      break;
    case "TSNamedTupleMember":
      printTSTupleElement(node, state);
      break;
    case "TSQualifiedName":
      printTSTypeName(node, state);
      break;
    case "TSOptionalType":
    case "TSRestType":
      printTSTupleElement(node, state);
      break;
    case "TSJSDocUnknownType":
      printSpaceBeforeIdentifier(state);
      writeIdent(state, "unknown");
      break;
    case "TSJSDocNullableType":
      if (node.postfix) {
        printTSType(tsTypeAnnotationOf(node.typeAnnotation), state);
        write(state, "?", CAT_QUESTION);
      } else {
        debugAssertLastFresh(state);
        if (state.last === CAT_QUESTION) write(state, " ", CAT_OTHER);
        write(state, "?", CAT_QUESTION);
        printTSType(tsTypeAnnotationOf(node.typeAnnotation), state);
      }
      break;
    case "TSJSDocNonNullableType":
      if (node.postfix) {
        printTSType(tsTypeAnnotationOf(node.typeAnnotation), state);
        write(state, "!", CAT_OP_UN_NOT);
      } else {
        // `CAT_OP_LT_THEN_UN_NOT` exists to keep a `--` written next from completing `<!--`.
        // That can't happen here - a type follows the `!`, and no type starts with `--`.
        // So `CAT_OP_UN_NOT` is always safe here.
        // In debug builds we have to use `CAT_OP_LT_THEN_UN_NOT` after a `<` (e.g. `Array<!string>`),
        // because `debugAssertCategoryMatches` requires it for every `!` which follows a `<`,
        // and would throw in tests if it's not.
        // In release builds, we use `CAT_OP_UN_NOT` unconditionally, to avoid the branch.
        debugAssertLastFresh(state);
        write(state, "!", DEBUG && state.last === CAT_LT ? CAT_OP_LT_THEN_UN_NOT : CAT_OP_UN_NOT);
        printTSType(tsTypeAnnotationOf(node.typeAnnotation), state);
      }
      break;
    default:
      throwUnknownNode(node, "TS type");
  }
  if (COMMENTS && node.comment) printTrailing(node.comment.trailing, state);
}

/**
 * A dotted type name, printed by recursing down the `left` spine, so only the leftmost segment
 * takes the space-before-identifier check - every other segment follows a `.`.
 *
 * `this` is one of the names a qualified name can be rooted at, hence the `ThisExpression` arm.
 *
 * @param node - TS type name
 * @param state - Printer state
 */
function printTSTypeName(
  node: ESTree.TSTypeName | ESTree.IdentifierName | ESTree.BindingIdentifier,
  state: State,
): void {
  if (node.type === "TSQualifiedName") {
    printTSTypeName(node.left, state);
    write(state, ".", CAT_OTHER);
    // ESTree folds nested namespaces into the qualified name of the outer declaration.
    if (COMMENTS && node.comment) printLeading(node.comment, state);
    printIdentifier(node.right, state);
    if (COMMENTS && node.comment) printTrailing(node.comment.trailing, state);
  } else if (node.type === "ThisExpression") {
    printSpaceBeforeIdentifier(state);
    writeWithMap(state, "this", CAT_IDENT, node.start, node.end, node);
  } else {
    printSpaceBeforeIdentifier(state);
    printIdentifier(node, state);
  }
}

/**
 * The `<...>` on a type reference, call, `new` expression or JSX element name.
 * Every one of those sites has the list as an optional field, so the null check lives here
 * rather than at each call site.
 *
 * @param typeArguments - Type arguments, or `null` / `undefined` if there are none
 * @param state - Printer state
 */
export function printTypeArguments(
  typeArguments: ESTree.TSTypeParameterInstantiation | null | undefined,
  state: State,
): void {
  if (typeArguments == null) return;
  if (COMMENTS && typeArguments.comment) printAfterToken(typeArguments.comment.leading, state);

  write(state, "<", CAT_LT);

  const { params } = typeArguments;
  const { length } = params;
  for (let i = 0; i < length; i++) {
    if (i > 0) write(state, ", ", CAT_OTHER);
    printTSType(params[i], state);
  }

  write(state, ">", CAT_OTHER);
  if (COMMENTS && typeArguments.comment) printTrailing(typeArguments.comment.trailing, state);
}

/**
 * Literal types go through the expression printer under `CTX_TYPESCRIPT`, which makes a numeric literal
 * print its raw text instead of a reformatted value.
 *
 * A unary operand such as `-1` prints at `PREC_COMMA` precedence so it is not wrapped, as in Oxc.
 *
 * @param literal - Literal type's literal
 * @param state - Printer state
 */
function printTSLiteral(literal: ESTree.TSLiteral, state: State): void {
  // A literal type holds a `Literal`, a `TemplateLiteral` or a `UnaryExpression` and nothing else,
  // and the first of those is what a literal type nearly always is, so it goes straight to its
  // printer rather than back through the expression dispatch.
  if (literal.type === "Literal") {
    printLiteral(literal, state, PREC_LOWEST, CTX_TYPESCRIPT);
  } else {
    printExpression(
      literal,
      state,
      literal.type === "UnaryExpression" ? PREC_COMMA : PREC_LOWEST,
      CTX_TYPESCRIPT,
    );
  }
}

/**
 * Members joined with `|`, each wrapped where `parenthesizeTypeOfUnionType` says so.
 * No leading `|` is printed, so a union node holding a single member prints as that member alone.
 *
 * @param node - TS union type
 * @param state - Printer state
 */
function printTSUnionType(node: ESTree.TSUnionType, state: State): void {
  const { types } = node;
  const { length } = types;
  for (let i = 0; i < length; i++) {
    if (i > 0) write(state, " | ", CAT_OTHER);

    const wrap = parenthesizeTypeOfUnionType(types[i]);
    if (COMMENTS && i > 0 && node.comment?.dangling.length) {
      if (wrap) printBefore(node.comment.dangling, state);
      else printTypeMemberComments(node.comment.dangling, types[i], state);
    }
    if (wrap) write(state, "(", CAT_OTHER);
    printTSType(types[i], state);
    if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
  }
}

/**
 * Whether a union member has to be parenthesized. Function, constructor, conditional and `infer` types
 * are wrapped because their bodies would otherwise run on past the `|`, and a nested union of more than
 * one member is wrapped as Oxc does.
 *
 * `oxc_codegen` decides here whether a type prints starting with a non-identifier character,
 * so a preceding keyword needs no separating space. In pretty mode a space is printed either way,
 * so nothing computes it.
 *
 * @param ty - Union member
 */
function parenthesizeTypeOfUnionType(ty: ESTree.TSType): boolean {
  switch (ty.type) {
    case "TSUnionType":
      return ty.types.length > 1;
    case "TSFunctionType":
    case "TSConstructorType":
    case "TSConditionalType":
    case "TSInferType":
      return true;
    default:
      return false;
  }
}

/**
 * The `&` counterpart of `printTSUnionType`, down to reusing the union's wrapping rule for members
 * which are not themselves intersections.
 *
 * @param node - TS intersection type
 * @param state - Printer state
 */
function printTSIntersectionType(node: ESTree.TSIntersectionType, state: State): void {
  const { types } = node;
  const { length } = types;
  for (let i = 0; i < length; i++) {
    if (i > 0) write(state, " & ", CAT_OTHER);

    const wrap = parenthesizeTypeOfIntersectionType(types[i]);
    if (COMMENTS && i > 0 && node.comment?.dangling.length) {
      if (wrap) printBefore(node.comment.dangling, state);
      else printTypeMemberComments(node.comment.dangling, types[i], state);
    }
    if (wrap) write(state, "(", CAT_OTHER);
    printTSType(types[i], state);
    if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
  }
}

/**
 * A nested intersection of more than one member is wrapped, and anything else falls through to
 * `parenthesizeTypeOfUnionType` - which is what parenthesizes a union inside an intersection, where
 * `&` binds tighter than `|`.
 *
 * @param ty - Intersection member
 */
function parenthesizeTypeOfIntersectionType(ty: ESTree.TSType): boolean {
  if (ty.type === "TSIntersectionType") return ty.types.length > 1;
  return parenthesizeTypeOfUnionType(ty);
}

/**
 * The wrapping rule for the operand of a postfix construct - `T[]`, `T[K]` and a tuple's `T?`. All of
 * those bind tighter than the listed types, so an unwrapped operand would re-parse with the postfix
 * applied to only its last member.
 *
 * @param ty - Operand of the postfix construct
 */
function parenthesizeTypeOfPostfixType(ty: ESTree.TSType): boolean {
  switch (ty.type) {
    case "TSUnionType":
    case "TSIntersectionType":
    case "TSFunctionType":
    case "TSConstructorType":
    case "TSConditionalType":
    case "TSInferType":
    case "TSTypeOperator":
      return true;
    default:
      return false;
  }
}

/**
 * An empty type literal collapses to `{}`. Otherwise every member goes on its own indented line closed
 * with `;`, and the closing brace is indented back to the level of whatever contains it.
 *
 * @param node - TS type literal
 * @param state - Printer state
 */
function printTSTypeLiteral(node: ESTree.TSTypeLiteral, state: State): void {
  const { members } = node;
  const { length } = members;
  if (length === 0) {
    writeWithMapNoLast(state, "{", node.start, node.end, node);
    if (COMMENTS && node.comment) printDangling(node.comment.dangling, state, true);
    writeWithMapEnd(state, "}", CAT_OTHER, node.start, node.end, node);
    return;
  }

  writeWithMap(state, "{\n", CAT_OTHER, node.start, node.end, node);
  state.indentLevel++;

  for (let i = 0; i < length; i++) {
    printIndent(state);
    printMember(members[i], state, CTX_TYPESCRIPT);
  }

  state.indentLevel--;
  printIndent(state);
  writeWithMapEnd(state, "}", CAT_OTHER, node.start, node.end, node);
}

/**
 * The members of a type literal or an interface body. `ctx` reaches the expression printer only through
 * computed keys and literal keys, which are the only places an expression can appear in a signature.
 *
 * Accessor signatures keep their `get`/`set` prefix, index signatures go to `printTSIndexSignature`,
 * and an unrecognized member type throws.
 *
 * @param node - TS signature
 * @param state - Printer state
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printTSSignature(node: ESTree.TSSignature, state: State, ctx: number): void {
  switch (node.type) {
    case "TSPropertySignature":
      if (node.readonly) write(state, "readonly ", CAT_OTHER);
      printCommentedSignatureKey(node, state, ctx);
      if (node.typeAnnotation != null) printTypeAnnotation(node.typeAnnotation, state);
      break;
    case "TSIndexSignature":
      printTSIndexSignature(node, state);
      break;
    case "TSMethodSignature":
      if (node.kind === "get") {
        write(state, "get ", CAT_OTHER);
      } else if (node.kind === "set") {
        write(state, "set ", CAT_OTHER);
      }

      printCommentedSignatureKey(node, state, ctx);
      printTypeParameters(node.typeParameters, state);
      printParenParams(node.params, state, COMMENTS ? node.comment : undefined);
      if (node.returnType != null) printTypeAnnotation(node.returnType, state);
      break;
    case "TSCallSignatureDeclaration":
      printTypeParameters(node.typeParameters, state);
      printParenParams(node.params, state, COMMENTS ? node.comment : undefined);
      if (node.returnType != null) printTypeAnnotation(node.returnType, state);
      break;
    case "TSConstructSignatureDeclaration":
      write(state, "new ", CAT_OTHER);
      printTypeParameters(node.typeParameters, state);
      printParenParams(node.params, state, COMMENTS ? node.comment : undefined);
      if (node.returnType != null) printTypeAnnotation(node.returnType, state);
      break;
    default:
      throwUnknownNode(node, "signature");
  }
}

/**
 * A signature's key.
 * A string key is re-printed by `printString` rather than passed to the expression printer,
 * so it comes out in the printer's own quotes instead of whatever the source used.
 *
 * @param key - Signature's key
 * @param state - Printer state
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printSignatureKey(key: ESTree.PropertyKey, state: State, ctx: number): void {
  switch (key.type) {
    case "Identifier":
      printSpaceBeforeIdentifier(state);
      printIdentifier(key, state);
      break;
    case "PrivateIdentifier":
      writeWithMapNamedPrivate(state, key.name, key.start, key.end, key);
      break;
    case "Literal":
      if (typeof key.value === "string") {
        printString(state, key.value, key.start, key.end, key);
      } else {
        printLiteral(key, state, PREC_COMMA, ctx);
      }
      break;
    default:
      printExpression(key, state, PREC_COMMA, ctx);
  }
}

/**
 * The `: T` half of an annotated binding, parameter, property or return type.
 * Takes the wrapper node the AST stores rather than the type inside it, so a caller
 * can pass the field straight through.
 *
 * @param annotation - Type annotation
 * @param state - Printer state
 */
export function printTypeAnnotation(annotation: ESTree.TSTypeAnnotation, state: State): void {
  if (COMMENTS && annotation.comment) printAfterToken(annotation.comment.leading, state);
  write(state, ": ", CAT_OTHER);
  if (COMMENTS && annotation.comment) printBefore(annotation.comment.dangling, state);
  printTSType(tsTypeAnnotationOf(annotation), state);
  if (COMMENTS && annotation.comment) printTrailing(annotation.comment.trailing, state);
}

/**
 * TS-ESTree wraps types in a `TSTypeAnnotation` node.
 * Fields vary in whether they hold that wrapper or a bare type, so every read which could be either
 * goes through here instead of the callers knowing which.
 *
 * @param annotation - Type annotation, or a bare type
 */
function tsTypeAnnotationOf(annotation: ESTree.TSTypeAnnotation | ESTree.TSType): ESTree.TSType {
  return annotation.type === "TSTypeAnnotation" ? annotation.typeAnnotation : annotation;
}

/**
 * `[key: K]: V`, shared by type literals, interfaces and class bodies -
 * only the last of those can carry the `static` modifier.
 *
 * ESTree models the parameter as a list, but an index signature has exactly one -
 * Oxc's own AST stores a single parameter - so only the first entry is read.
 *
 * @param node - TS index signature
 * @param state - Printer state
 */
export function printTSIndexSignature(node: ESTree.TSIndexSignature, state: State): void {
  if (node.static) write(state, "static ", CAT_OTHER);
  if (node.readonly) write(state, "readonly ", CAT_OTHER);

  if (COMMENTS && node.comment) printBefore(node.comment.dangling, state);
  write(state, "[", CAT_OTHER);

  const parameter = node.parameters[0];
  if (COMMENTS && parameter.comment) printLeading(parameter.comment, state);
  writeIdent(state, parameter.name);

  printTypeAnnotation(parameter.typeAnnotation, state);
  if (COMMENTS && parameter.comment) printTrailing(parameter.comment.trailing, state);
  write(state, "]", CAT_CLOSE_BRACKET);
  printTypeAnnotation(node.typeAnnotation, state);
}

/**
 * The `<...>` on a declaration.
 * Two or more parameters print one per indented line while a single one stays inline,
 * which is Oxc's rule rather than a decision taken from the printed width.
 * As with `printTypeArguments`, a missing list is not an error.
 *
 * @param typeParameters - Type parameters, or `null` / `undefined` if there are none
 * @param state - Printer state
 */
export function printTypeParameters(
  typeParameters: ESTree.TSTypeParameterDeclaration | null | undefined,
  state: State,
): void {
  if (typeParameters == null) return;

  const { params } = typeParameters;
  const { length } = params;
  const dangling = COMMENTS ? typeParameters.comment?.dangling : undefined;
  const isMultiLine = length >= 2 || !!dangling?.length;

  write(state, "<", CAT_LT);

  if (isMultiLine) {
    state.indentLevel++;

    for (let i = 0; i < length; i++) {
      write(state, i !== 0 ? ",\n" : "\n", CAT_OTHER);
      printIndent(state);
      const param = params[i];
      if (COMMENTS && param.comment) printLeading(param.comment, state, true);
      printTSTypeParameter(param, state);
      if (COMMENTS && (i + 1 < length || !dangling?.length)) {
        printTrailing(param.comment?.trailing, state);
      }
    }

    write(state, dangling?.length ? ",\n" : "\n", CAT_OTHER);
    if (COMMENTS && dangling?.length && length) {
      printStandalone(params[length - 1].comment?.trailing, state);
    }
    if (COMMENTS) printStandalone(dangling, state);
    state.indentLevel--;
    printIndent(state);
  } else {
    for (let i = 0; i < length; i++) {
      if (i > 0) write(state, ", ", CAT_OTHER);
      printTSTypeParameter(params[i], state);
      if (COMMENTS) printTrailing(params[i].comment?.trailing, state);
    }

    // `<T,>() => {}` - the comma stops it parsing as a JSX element
    if (state.isJsx) write(state, ",", CAT_OTHER);
  }

  write(state, ">", CAT_OTHER);
}

/**
 * `infer U` or `infer U extends C`.
 *
 * An `infer` constraint is parsed with conditional types disallowed, so a conditional constraint is wrapped -
 * `infer U extends A extends B ? C : D` would end the constraint at `A`.
 *
 * @param node - TS infer type
 * @param state - Printer state
 */
function printTSInferType(node: ESTree.TSInferType, state: State): void {
  const { name, constraint } = node.typeParameter;
  write(state, "infer ", CAT_OTHER);
  printIdentifier(name, state);
  if (constraint == null) return;

  write(state, " extends ", CAT_OTHER);
  const wrap = constraint.type === "TSConditionalType";
  if (wrap) write(state, "(", CAT_OTHER);
  printTSType(constraint, state);
  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * One type parameter with its modifiers, constraint and default. The modifiers are independent flags, so
 * the fixed print order here - `const`, `in`, `out` - is what gives them an order at all.
 *
 * @param node - TS type parameter
 * @param state - Printer state
 */
function printTSTypeParameter(node: ESTree.TSTypeParameter, state: State): void {
  if (COMMENTS && node.comment) {
    printBefore(node.comment.leading, state, false, node.comment.dangling);
  }
  // No `printSpaceBeforeIdentifier` needed, either here or before the name.
  //
  // `last` is always `CAT_LT` or `CAT_OTHER` here:
  // - Each type parameter follows `<`, `, ` or a newline plus indent in its list.
  // - Each modifier below ends in a space.
  // So nothing an identifier could run into ever precedes one.
  //
  // With no reader of `last` left between the modifiers and the name, the modifiers need not record
  // themselves either - the name below is a real write, and always reached.

  if (node.const) writeNoLast(state, "const ");
  if (node.in) writeNoLast(state, "in ");
  if (node.out) writeNoLast(state, "out ");

  printIdentifier(node.name, state);

  if (node.constraint != null) {
    write(state, " extends ", CAT_OTHER);
    printTSType(node.constraint, state);
  }

  if (node.default != null) {
    write(state, " = ", CAT_OTHER);
    printTSType(node.default, state);
  }
}

/**
 * `<T>(a: A) => R`.
 * The arrow comes from `printParenParamsArrow`, so the return type is printed as a bare type
 * rather than through `printTypeAnnotation`, which would put a `:` in front of it.
 *
 * @param node - TS function type
 * @param state - Printer state
 */
function printTSFunctionType(
  node: ESTree.TSFunctionType | ESTree.TSConstructorType,
  state: State,
): void {
  printTypeParameters(node.typeParameters, state);
  if (COMMENTS && node.comment && node.typeParameters) printTrailing(node.comment.dangling, state);
  if (COMMENTS && node.returnType.comment?.leading.length) {
    printParenParams(node.params, state, node.comment);
    printTrailing(node.returnType.comment.leading, state);
    write(state, " => ", CAT_OTHER);
  } else printParenParamsArrow(node.params, state, COMMENTS ? node.comment : undefined);
  printTSType(tsTypeAnnotationOf(node.returnType), state);
}

/**
 * The forms only legal inside a tuple - `T?`, `...T` and a labelled `label: T`.
 * Anything else falls through to `printTSType`.
 *
 * The optional form borrows the postfix wrapping rule, since a trailing `?` binds as tightly as `[]`.
 *
 * @param node - TS tuple element
 * @param state - Printer state
 */
function printTSTupleElement(node: ESTree.TSTupleElement, state: State): void {
  switch (node.type) {
    case "TSOptionalType": {
      const wrap = parenthesizeTypeOfPostfixType(node.typeAnnotation);
      if (wrap) write(state, "(", CAT_OTHER);
      printTSType(node.typeAnnotation, state);
      if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
      write(state, "?", CAT_QUESTION);
      break;
    }
    case "TSRestType":
      write(state, "...", CAT_OTHER);
      printTSType(node.typeAnnotation, state);
      break;
    case "TSNamedTupleMember":
      printIdentifier(node.label, state);
      if (node.optional) write(state, "?", CAT_QUESTION);
      if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
      write(state, ": ", CAT_OTHER);
      printTSType(node.elementType, state);
      break;
    default:
      printTSType(node, state);
  }
}

/**
 * `C extends E ? T : F`. The check type is wrapped when it is a function, constructor or conditional
 * type, or ends in a bare `asserts` reference. The extends type is wrapped only when it is itself
 * conditional - otherwise its `?` would be read as this conditional's.
 *
 * @param node - TS conditional type
 * @param state - Printer state
 */
function printTSConditionalType(node: ESTree.TSConditionalType, state: State): void {
  const { checkType, extendsType } = node;
  const checkTypeType = checkType.type;
  const checkWrap =
    (COMMENTS && endsWithLine(checkType.comment?.trailing))
    || checkTypeType === "TSFunctionType"
    || checkTypeType === "TSConstructorType"
    || checkTypeType === "TSConditionalType"
    || endsWithAssertsReference(checkType, checkTypeType);

  if (checkWrap) write(state, "(", CAT_OTHER);
  printTSType(checkType, state);
  if (checkWrap) write(state, ")", CAT_CLOSE_BRACKET);

  write(state, " extends ", CAT_OTHER);

  if (COMMENTS && node.comment) printBefore(node.comment.dangling, state);
  const extendsWrapped = extendsType.type === "TSConditionalType";

  if (extendsWrapped) write(state, "(", CAT_OTHER);
  printTSType(extendsType, state);
  if (extendsWrapped) write(state, ")", CAT_CLOSE_BRACKET);

  write(state, " ? ", CAT_OTHER);
  printTSType(node.trueType, state);

  write(state, " : ", CAT_OTHER);
  printTSType(node.falseType, state);
}

/**
 * Whether a type prints ending in a bare reference to a type named `asserts`.
 *
 * TypeScript reads `asserts` followed by an identifier or keyword on the same line as the start of an
 * `asserts x` predicate, so `(asserts) extends T ? A : B` must keep its parentheses wherever a keyword
 * can follow the type. The rightmost edge is walked through the nodes that print a child type last -
 * the last member of a union or intersection, a type operator's operand, a function or constructor
 * type's return type, a conditional's false type, a type predicate's type, an `infer` type's constraint,
 * and the operand of a prefix `?` or `!`. A child the printer parenthesizes anyway may also count,
 * which only adds redundant parentheses.
 *
 * `tyType` must be the `type` of `ty`.
 *
 * @param ty - Type
 * @param tyType - `ty.type`
 */
function endsWithAssertsReference(ty: ESTree.TSType, tyType: ESTree.TSType["type"]): boolean {
  debugAssert(tyType === ty.type, "`tyType` must equal `ty.type`");

  for (;;) {
    switch (tyType) {
      case "TSTypeReference":
        debugAssert(ty.type === tyType);
        return (
          ty.typeArguments == null
          && ty.typeName.type === "Identifier"
          && ty.typeName.name === "asserts"
        );
      case "TSUnionType":
      case "TSIntersectionType": {
        debugAssert(ty.type === tyType);
        const { types } = ty;
        if (types.length === 0) return false;
        ty = types[types.length - 1];
        tyType = ty.type;
        break;
      }
      case "TSTypeOperator":
        debugAssert(ty.type === tyType);
        ty = ty.typeAnnotation;
        tyType = ty.type;
        break;
      case "TSFunctionType":
      case "TSConstructorType":
        debugAssert(ty.type === tyType);
        ty = tsTypeAnnotationOf(ty.returnType);
        tyType = ty.type;
        break;
      case "TSConditionalType":
        debugAssert(ty.type === tyType);
        ty = ty.falseType;
        tyType = ty.type;
        break;
      case "TSTypePredicate":
        debugAssert(ty.type === tyType);
        if (ty.typeAnnotation == null) return false;
        ty = tsTypeAnnotationOf(ty.typeAnnotation);
        tyType = ty.type;
        break;
      case "TSInferType": {
        debugAssert(ty.type === tyType);
        const { constraint } = ty.typeParameter;
        if (constraint == null) return false;
        ty = constraint;
        tyType = ty.type;
        break;
      }
      case "TSJSDocNullableType":
      case "TSJSDocNonNullableType":
        debugAssert(ty.type === tyType);
        if (ty.postfix) return false;
        ty = tsTypeAnnotationOf(ty.typeAnnotation);
        tyType = ty.type;
        break;
      default:
        return false;
    }
  }
}

/**
 * `{ [K in C]: T }`.
 * Both `readonly` and `?` are tri-state - present, added with `+`, or removed with `-` -
 * and the type annotation is optional.
 *
 * The braces are padded with spaces and the whole type stays on one line, however large it is.
 *
 * @param node - TS mapped type
 * @param state - Printer state
 */
function printTSMappedType(node: ESTree.TSMappedType, state: State): void {
  writeNoLast(state, "{ ");

  const { readonly } = node;
  if (readonly === true) {
    writeNoLast(state, "readonly ");
  } else if (readonly === "+") {
    writeNoLast(state, "+readonly ");
  } else if (readonly === "-") {
    writeNoLast(state, "-readonly ");
  }

  const groups =
    COMMENTS && node.comment?.dangling.length
      ? splitComments(node.comment.dangling, node.key.start, state)
      : null;
  if (COMMENTS && groups) printBefore(groups[0], state, true);
  writeNoLast(state, "[");
  printIdentifier(node.key, state);
  write(state, " in ", CAT_OTHER);

  const { constraint } = node;
  const constraintWrap =
    node.nameType != null && endsWithAssertsReference(constraint, constraint.type);
  if (constraintWrap) write(state, "(", CAT_OTHER);
  printTSType(constraint, state);
  if (constraintWrap) write(state, ")", CAT_CLOSE_BRACKET);

  if (node.nameType != null) {
    write(state, " as ", CAT_OTHER);
    printTSType(node.nameType, state);
  }

  writeNoLast(state, "]");

  const { optional } = node;
  if (optional === true) {
    writeNoLast(state, "?");
  } else if (optional === "+") {
    writeNoLast(state, "+?");
  } else if (optional === "-") {
    writeNoLast(state, "-?");
  }

  let tail = groups?.[1];
  if (node.typeAnnotation != null) {
    if (COMMENTS && tail?.length) {
      const [before, after] = splitComments(tail, node.typeAnnotation.start, state);
      printTrailing(before, state);
      tail = after;
    }
    write(state, ": ", CAT_OTHER);
    printTSType(tsTypeAnnotationOf(node.typeAnnotation), state);
  }

  if (COMMENTS && tail?.length) {
    write(state, ";", CAT_OTHER);
    printAfterToken(tail, state);
  }
  write(state, COMMENTS && endsWithLine(tail) ? "}" : " }", CAT_OTHER);
}

/**
 * `keyof T`, `unique symbol` and `readonly T[]`. The operator is written as an identifier so a keyword
 * before it keeps its separating space, and the operand is wrapped where the operator would otherwise
 * bind to only part of it.
 *
 * @param node - TS type operator
 * @param state - Printer state
 */
function printTSTypeOperator(node: ESTree.TSTypeOperator, state: State): void {
  writeIdent(state, node.operator);

  write(state, " ", CAT_OTHER);

  if (COMMENTS && node.comment) printBefore(node.comment.dangling, state);
  const ty = tsTypeAnnotationOf(node.typeAnnotation);
  const tyType = ty.type;
  const wrap =
    tyType === "TSUnionType"
    || tyType === "TSIntersectionType"
    || tyType === "TSFunctionType"
    || tyType === "TSConstructorType"
    || tyType === "TSConditionalType";

  if (wrap) write(state, "(", CAT_OTHER);
  printTSType(ty, state);
  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * `x is T`, with the optional `asserts` prefix.
 * The `is T` half is optional too, which is what makes a bare `asserts x` print.
 *
 * @param node - TS type predicate
 * @param state - Printer state
 */
function printTSTypePredicate(node: ESTree.TSTypePredicate, state: State): void {
  if (node.asserts) write(state, "asserts ", CAT_OTHER);

  const { parameterName } = node;
  if (parameterName.type === "TSThisType") {
    writeIdent(state, "this");
  } else {
    printSpaceBeforeIdentifier(state);
    printIdentifier(parameterName, state);
  }

  if (node.typeAnnotation != null) {
    write(state, " is ", CAT_OTHER);
    if (COMMENTS && node.typeAnnotation.comment) printLeading(node.typeAnnotation.comment, state);
    printTSType(tsTypeAnnotationOf(node.typeAnnotation), state);
  }
}

/**
 * The operand of `typeof`, which is a name in every case but `import("...")` -
 * an import type can stand where a name would.
 *
 * @param node - TS type query expression name
 * @param state - Printer state
 */
function printTSTypeQueryExprName(node: ESTree.TSTypeQueryExprName, state: State): void {
  if (node.type === "TSImportType") {
    printTSImportType(node, state);
  } else {
    printTSTypeName(node, state);
  }
}

/**
 * `import("mod", options).Q<T>`.
 *
 * The module specifier is re-printed as a string literal rather than copied,
 * so it comes out in the printer's own quotes.
 *
 * The options argument prints at `PREC_LOWEST` through the expression printer,
 * and both the qualifier and the type arguments are optional.
 *
 * @param node - TS import type
 * @param state - Printer state
 */
function printTSImportType(node: ESTree.TSImportType, state: State): void {
  write(state, "import(", CAT_OTHER);

  printString(state, node.source.value, node.source.start, node.source.end, node.source);

  if (node.options != null) {
    write(state, ", ", CAT_OTHER);
    printExpression(node.options, state, PREC_LOWEST, CTX_TYPESCRIPT);
  }

  write(state, ")", CAT_CLOSE_BRACKET);

  if (node.qualifier != null) {
    write(state, ".", CAT_OTHER);
    printTSImportTypeQualifier(node.qualifier, state);
  }

  printTypeArguments(node.typeArguments, state);
}

/**
 * The dotted chain after `import(...)`.
 * Every segment follows a `.` written by the caller, so unlike `printTSTypeName`,
 * no space-before-identifier check is needed.
 *
 * @param node - TS import type qualifier
 * @param state - Printer state
 */
function printTSImportTypeQualifier(node: ESTree.TSImportTypeQualifier, state: State): void {
  if (node.type === "TSQualifiedName") {
    printTSImportTypeQualifier(node.left, state);
    write(state, ".", CAT_OTHER);
    writeIdent(state, node.right.name);
  } else {
    writeIdent(state, node.name);
  }
}

/**
 * The `<T>x` cast form, which TypeScript rejects in `.tsx` files but which still has to print.
 *
 * A `<` written immediately before would merge into `<<`, so `last` is checked and a space inserted -
 * Oxc does the same by looking at the last byte written. The operand prints at `PREC_EXPONENTIATION`,
 * which leaves `<T>-x` unwrapped.
 *
 * @param node - TS type assertion
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
export function printTSTypeAssertion(
  node: ESTree.TSTypeAssertion,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_PREFIX;
  if (wrap) write(state, "(", CAT_OTHER);

  debugAssertLastFresh(state);
  if (state.last === CAT_LT) write(state, " ", CAT_OTHER);

  write(state, "<", CAT_LT);

  // `< <T>() => T>x` requires a space to avoid `<<`
  if (node.typeAnnotation.type === "TSFunctionType") write(state, " ", CAT_OTHER);

  printTSType(node.typeAnnotation, state);
  write(state, ">", CAT_OTHER);
  printExpression(node.expression, state, PREC_EXPONENTIATION, ctx);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * `namespace X {}`, `module "x" {}` and `declare global {}`.
 * `global` is the one kind with no name of its own, so nothing is printed where the id would go.
 *
 * A missing body is the declaration form and ends in `;` instead of a block.
 *
 * @param node - TS module or global declaration
 * @param state - Printer state
 */
export function printTSModuleDeclaration(
  node: ESTree.TSModuleDeclaration | ESTree.TSGlobalDeclaration,
  state: State,
): void {
  if (node.declare) write(state, "declare ", CAT_OTHER);

  const { kind } = node;
  writeIdent(state, kind);

  if (kind !== "global") {
    write(state, " ", CAT_OTHER);
    const { id } = node;
    if (id.type === "Literal") {
      if (COMMENTS && id.comment) printLeading(id.comment, state);
      printString(state, id.value, id.start, id.end, id);
      if (COMMENTS && id.comment) printTrailing(id.comment.trailing, state);
    } else {
      printTSTypeName(id, state);
    }
  }

  if (kind === "module" && node.attributes != null) {
    write(
      state,
      COMMENTS && endsWithLine(node.id.comment?.trailing) ? "with " : " with ",
      CAT_OTHER,
    );
    let dangling = COMMENTS ? node.comment?.dangling : undefined;
    if (COMMENTS && dangling?.length && node.attributes.length) {
      const [before, after] = splitComments(dangling, node.attributes[0].start, state);
      printBefore(before, state);
      dangling = after;
    }
    printTSModuleAttributes(node.attributes, state, dangling);
  }

  const { body } = node;
  if (body == null) {
    write(state, ";", CAT_OTHER);
    return;
  }

  write(state, " ", CAT_OTHER);

  if (COMMENTS && body.comment) printLeading(body.comment, state);
  printModuleBlock(body, state);
  if (COMMENTS && body.comment) printTrailing(body.comment.trailing, state);
}

/**
 * Print the `{ ... }` attributes block of an ambient module declaration.
 *
 * ESTree exposes only the entries, so braces anchor to the first and last attribute to match
 * native codegen source maps.
 *
 * @param attributes - Import attributes
 * @param state - Printer state
 */
function printTSModuleAttributes(
  attributes: ESTree.ImportAttribute[],
  state: State,
  dangling: ESTree.NodeComment[] | undefined,
): void {
  const { length } = attributes;
  if (length === 0) {
    if (COMMENTS && dangling?.length) {
      write(state, "{", CAT_OTHER);
      printDangling(dangling, state, true);
      write(state, "}", CAT_OTHER);
    } else write(state, "{}", CAT_OTHER);
    return;
  }

  const first = attributes[0];
  const last = attributes[length - 1];
  writeWithMap(state, "{\n", CAT_OTHER, first.start, first.end, first);
  state.indentLevel++;
  for (let i = 0; i < length; i++) {
    printIndent(state);
    const { key, value } = attributes[i];
    const comment = COMMENTS ? attributes[i].comment : undefined;
    if (comment) printLeading(comment, state, true);
    if (COMMENTS && key.comment) printLeading(key.comment, state, true);
    if (key.type === "Identifier") {
      writeIdent(state, key.name);
    } else {
      printString(state, key.value, key.start, key.end, key);
    }
    if (COMMENTS && key.comment) printTrailing(key.comment.trailing, state);
    write(state, ": ", CAT_OTHER);
    if (COMMENTS && value.comment) printLeading(value.comment, state, true);
    printString(state, value.value, value.start, value.end, value);
    if (COMMENTS && value.comment) printTrailing(value.comment.trailing, state);
    if (comment) printTrailing(comment.trailing, state);
    write(state, ";\n", CAT_OTHER);
  }
  if (COMMENTS) printStandalone(dangling, state);
  state.indentLevel--;
  printIndent(state);
  writeWithMapEnd(state, "}", CAT_OTHER, last.start, last.end, last);
}

/**
 * The body of a namespace or module. It goes through `printDirectivesAndStatements` rather than a
 * plain statement loop, so a directive prologue inside a module block is still recognized.
 *
 * @param body - Module block
 * @param state - Printer state
 */
function printModuleBlock(body: ESTree.TSModuleBlock, state: State): void {
  const statements = body.body;
  if (statements.length === 0 && (!COMMENTS || !body.comment?.dangling.length)) {
    writeWithMapNoLast(state, "{", body.start, body.end, body);
    writeWithMapEnd(state, "}", CAT_OTHER, body.start, body.end, body);
    return;
  }

  writeWithMap(state, "{\n", CAT_OTHER, body.start, body.end, body);

  state.indentLevel++;
  if (COMMENTS) printStandalone(body.comment?.dangling, state);
  printDirectivesAndStatements(statements, state);
  state.indentLevel--;

  printIndent(state);
  writeWithMapEnd(state, "}", CAT_OTHER, body.start, body.end, body);
}

/**
 * `interface X<T> extends A, B { ... }`.
 * A heritage clause is an expression plus optional type arguments rather than a type,
 * so its expression prints at `PREC_CALL` precedence through the expression printer.
 *
 * The body uses the same one-member-per-line layout as `printTSTypeLiteral`,
 * including the `{}` form when there are no members.
 *
 * @param node - TS interface declaration
 * @param state - Printer state
 */
export function printTSInterfaceDeclaration(
  node: ESTree.TSInterfaceDeclaration,
  state: State,
): void {
  printSpaceBeforeIdentifier(state);

  if (node.declare) write(state, "declare ", CAT_OTHER);

  write(state, "interface ", CAT_OTHER);

  printIdentifier(node.id, state);

  printTypeParameters(node.typeParameters, state);

  if (COMMENTS && node.typeParameters?.comment) {
    printTrailing(node.typeParameters.comment.trailing, state);
  }
  const extendsClauses = node.extends;
  if (extendsClauses != null && extendsClauses.length > 0) {
    write(state, " extends ", CAT_OTHER);

    const { length } = extendsClauses;
    for (let i = 0; i < length; i++) {
      if (i > 0) write(state, ", ", CAT_OTHER);
      const clause = extendsClauses[i];
      if (COMMENTS && clause.comment) printLeading(clause.comment, state);
      printExpression(clause.expression, state, PREC_CALL, CTX_NONE);
      printTypeArguments(clause.typeArguments, state);
      if (COMMENTS && clause.comment) printTrailing(clause.comment.trailing, state);
    }
  }

  if (
    !COMMENTS
    || !endsWithLine((extendsClauses?.at(-1) ?? node.typeParameters)?.comment?.trailing)
  ) {
    write(state, " ", CAT_OTHER);
  }

  if (COMMENTS && node.body.comment) printLeading(node.body.comment, state);
  const members = node.body.body;
  const { length } = members;
  if (length === 0) {
    writeWithMapNoLast(state, "{", node.body.start, node.body.end, node.body);
    if (COMMENTS && node.body.comment) printDangling(node.body.comment.dangling, state, true);
    writeWithMapEnd(state, "}", CAT_OTHER, node.body.start, node.body.end, node.body);
    return;
  }

  writeWithMap(state, "{\n", CAT_OTHER, node.body.start, node.body.end, node.body);
  state.indentLevel++;

  for (let i = 0; i < length; i++) {
    printIndent(state);
    printMember(members[i], state, CTX_NONE);
  }

  state.indentLevel--;
  printIndent(state);
  writeWithMapEnd(state, "}", CAT_OTHER, node.body.start, node.body.end, node.body);
}

/**
 * `type X<T> = ...`, including the `declare` form.
 * An alias body is the one position where a type can need parentheses purely because of what it starts with -
 * see `isLeftmostIntrinsicReference`.
 *
 * @param node - TS type alias declaration
 * @param state - Printer state
 */
export function printTSTypeAliasDeclaration(
  node: ESTree.TSTypeAliasDeclaration,
  state: State,
): void {
  if (node.declare) write(state, "declare ", CAT_OTHER);

  write(state, "type ", CAT_OTHER);

  printIdentifier(node.id, state);

  printTypeParameters(node.typeParameters, state);

  write(state, " = ", CAT_OTHER);

  // A leftmost bare `intrinsic` reference must keep parentheses, otherwise it
  // re-parses as the `intrinsic` keyword.
  const needsParens = isLeftmostIntrinsicReference(node.typeAnnotation);
  if (needsParens) write(state, "(", CAT_OTHER);
  printTSType(node.typeAnnotation, state);
  if (needsParens) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * Whether the leftmost type printed in an alias body is a reference to a type named `intrinsic`,
 * which TypeScript reads as the `intrinsic` keyword unless it is parenthesized.
 * A reference carrying type arguments cannot be read as the keyword, so it does not count.
 *
 * The leftmost edge is walked with a loop rather than recursion - through array and indexed-access
 * object types, the first member of a union or intersection, and a conditional's check type.
 *
 * @param ty - Type alias's body
 */
function isLeftmostIntrinsicReference(ty: ESTree.TSType): boolean {
  for (;;) {
    switch (ty.type) {
      case "TSTypeReference":
        return (
          ty.typeArguments == null
          && ty.typeName.type === "Identifier"
          && ty.typeName.name === "intrinsic"
        );
      case "TSArrayType":
        ty = ty.elementType;
        break;
      case "TSIndexedAccessType":
        ty = ty.objectType;
        break;
      case "TSUnionType":
      case "TSIntersectionType":
        if (ty.types.length === 0) return false;
        ty = ty.types[0];
        break;
      case "TSConditionalType":
        ty = ty.checkType;
        break;
      default:
        return false;
    }
  }
}

/**
 * `enum X { ... }` with its `declare` and `const` modifiers.
 * Members print one per indented line with a comma after all but the last, and an enum with no members
 * collapses to `{}`.
 *
 * @param node - TS enum declaration
 * @param state - Printer state
 */
export function printTSEnumDeclaration(node: ESTree.TSEnumDeclaration, state: State): void {
  printSpaceBeforeIdentifier(state);

  if (node.declare) write(state, "declare ", CAT_OTHER);
  if (node.const) write(state, "const ", CAT_OTHER);

  write(state, "enum ", CAT_OTHER);

  printIdentifier(node.id, state);

  write(state, " ", CAT_OTHER);

  const { body } = node;
  if (COMMENTS && body.comment) printLeading(body.comment, state);
  const { members } = body;
  const { length } = members;
  if (length === 0 && (!COMMENTS || !body.comment?.dangling.length)) {
    writeWithMapNoLast(state, "{", body.start, body.end, body);
    writeWithMapEnd(state, "}", CAT_OTHER, body.start, body.end, body);
    return;
  }

  writeWithMap(state, "{\n", CAT_OTHER, body.start, body.end, body);
  state.indentLevel++;

  const lastIndex = length - 1;
  for (let i = 0; i < length; i++) {
    printIndent(state);
    const member = members[i];
    if (COMMENTS && member.comment) printLeading(member.comment, state, true);
    printTSEnumMember(member, state);
    if (i !== lastIndex || (COMMENTS && body.comment?.dangling.length)) {
      write(state, ",", CAT_OTHER);
    }
    if (COMMENTS && member.comment) printTrailing(member.comment.trailing, state, false);
    if (!COMMENTS || !endsWithLine(member.comment?.trailing)) write(state, "\n", CAT_OTHER);
  }
  if (COMMENTS) printStandalone(body.comment?.dangling, state);

  state.indentLevel--;
  printIndent(state);
  writeWithMapEnd(state, "}", CAT_OTHER, body.start, body.end, body);
}

/**
 * A member name is written bare when it is an identifier and quoted when it is a string, so `A` and `"a"`
 * stay distinct. A template name prints only its first quasi, as such a name has to be a constant string
 * and so has no substitutions.
 *
 * @param node - TS enum member
 * @param state - Printer state
 */
function printTSEnumMember(node: ESTree.TSEnumMember, state: State): void {
  const { id } = node;
  if (COMMENTS && node.computed && id.comment) {
    write(state, "[", CAT_OTHER);
    typeAssertIs<ESTree.StringLiteral | ESTree.TemplateLiteral>(id);
    printExpression(id, state, PREC_COMMA, CTX_NONE);
    write(state, "]", CAT_CLOSE_BRACKET);
  } else if (id.type === "Identifier") {
    printSpaceBeforeIdentifier(state);
    printIdentifier(id, state);
  } else if (id.type === "Literal") {
    if (COMMENTS && id.comment) printLeading(id.comment, state);
    printString(state, id.value, id.start, id.end, id);
    if (COMMENTS && id.comment) printTrailing(id.comment.trailing, state);
  } else {
    // Computed string/template member name
    if (id.type === "TemplateLiteral") {
      markMapAtStartOffset(state, 1, id.quasis[0].start, id.quasis[0].end, id.quasis[0]);
      writeNoLast(state, "[`");
      writeNoLast(state, id.quasis[0].value.raw);
      write(state, "`", CAT_OTHER);
    } else {
      write(state, "[", CAT_OTHER);
      printExpression(id, state, PREC_COMMA, CTX_NONE);
    }
    write(state, "]", CAT_CLOSE_BRACKET);
  }

  if (node.initializer != null) {
    write(state, COMMENTS && endsWithLine(id.comment?.trailing) ? "= " : " = ", CAT_OTHER);
    printExpression(node.initializer, state, PREC_COMMA, CTX_NONE);
  }
}

/**
 * `import X = require("mod")` and `import X = A.B`, which share everything up to the `=`.
 *
 * The `type` modifier goes after `import`, as `import type X = require("mod")` is the spelling TypeScript accepts.
 *
 * @param node - TS import equals declaration
 * @param state - Printer state
 */
export function printTSImportEqualsDeclaration(
  node: ESTree.TSImportEqualsDeclaration,
  state: State,
): void {
  write(state, "import ", CAT_OTHER);

  if (node.importKind === "type") write(state, "type ", CAT_OTHER);

  printIdentifier(node.id, state);

  write(state, " = ", CAT_OTHER);

  const ref = node.moduleReference;
  if (ref.type === "TSExternalModuleReference") {
    write(state, "require(", CAT_OTHER);
    printString(
      state,
      ref.expression.value,
      ref.expression.start,
      ref.expression.end,
      ref.expression,
    );
    write(state, ")", CAT_CLOSE_BRACKET);
  } else {
    printTSTypeName(ref, state);
  }
}

// Stripped parentheses can leave a line break on the operand or its parent.
// Keep both inside the parens so the postfix operator stays on the same line.
export function printTSPostfixOperand(
  node:
    | ESTree.TSAsExpression
    | ESTree.TSSatisfiesExpression
    | ESTree.TSNonNullExpression
    | ESTree.TSInstantiationExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const { expression } = node;
  const wrap =
    COMMENTS
    && (node.comment?.dangling.some(containsLineBreak)
      || hasPending(getComments(expression, state)?.leading, state)
      || expression.comment?.trailing.some(containsLineBreak));
  if (wrap) write(state, "(", CAT_OTHER);
  printExpression(expression, state, wrap ? PREC_LOWEST : precedence, ctx);
  if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

function printTypeMemberComments(
  group: ESTree.NodeComment[],
  member: ESTree.TSType,
  state: State,
): void {
  if (!group.length) return;
  while (
    !member.comment?.leading.length
    && (member.type === "TSIntersectionType" || member.type === "TSUnionType")
  ) {
    member = member.types[0];
  }
  printBefore(group, state, false, member.comment?.leading);
}

function printCommentedSignatureKey(
  node: ESTree.TSPropertySignature | ESTree.TSMethodSignature,
  state: State,
  ctx: number,
): void {
  const groups =
    COMMENTS && node.comment?.dangling.length
      ? splitComments(node.comment.dangling, node.key.start, state)
      : null;
  if (COMMENTS && groups) printBefore(groups[0], state);
  if (node.computed) {
    write(state, "[", CAT_OTHER);
    typeAssertIs<ESTree.Expression>(node.key);
    printExpression(node.key, state, PREC_COMMA, ctx);
    write(state, "]", CAT_CLOSE_BRACKET);
  } else {
    printSignatureKey(node.key, state, ctx);
  }
  if (node.optional && !node.computed) write(state, "?", CAT_QUESTION);
  if (COMMENTS && groups) printTrailing(groups[1], state);
  if (node.optional && node.computed) write(state, "?", CAT_QUESTION);
}

function printMember(node: ESTree.TSSignature, state: State, ctx: number): void {
  if (COMMENTS && node.comment) {
    printLeading(node.comment, state, true);
    if (node.type === "TSIndexSignature" && node.comment.dangling.some((c) => c.type === "Line")) {
      printBefore(node.comment.dangling, state, true);
    }
  }
  printTSSignature(node, state, ctx);
  if (COMMENTS && node.comment?.trailing.length) {
    write(state, ";", CAT_OTHER);
    printTrailing(node.comment.trailing, state, false);
    if (endsWithLine(node.comment.trailing)) return;
  } else {
    write(state, ";\n", CAT_OTHER);
    return;
  }
  write(state, "\n", CAT_OTHER);
}
