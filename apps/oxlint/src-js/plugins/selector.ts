import esquery from "esquery";
import visitorKeys from "../generated/keys.ts";
import {
  STATEMENT_NODE_TYPE_IDS,
  DECLARATION_NODE_TYPE_IDS,
  PATTERN_NODE_TYPE_IDS,
  EXPRESSION_NODE_TYPE_IDS,
  FUNCTION_NODE_TYPE_IDS,
  NODE_TYPE_IDS_MAP,
  NODE_TYPES_COUNT,
} from "../generated/type_ids.ts";
import { ancestors } from "../generated/walk.js";
import { debugAssert, typeAssertIs } from "../utils/asserts.ts";

import type { ESQueryOptions, Selector as EsquerySelector } from "esquery";
import type { Node as EsqueryNode } from "estree";
import type { Node } from "./types.ts";
import type { VisitFn } from "./visitor.ts";
import type { Node as ESTreeNode } from "../generated/types.d.ts";

const { matches: esqueryMatches, parse: esqueryParse } = esquery;

type NodeTypeId = number;

// These arrays should never be mutated.
// If they are, then `analyzeSelector` has a bug.
if (DEBUG) {
  Object.freeze(STATEMENT_NODE_TYPE_IDS);
  Object.freeze(DECLARATION_NODE_TYPE_IDS);
  Object.freeze(PATTERN_NODE_TYPE_IDS);
  Object.freeze(EXPRESSION_NODE_TYPE_IDS);
  Object.freeze(FUNCTION_NODE_TYPE_IDS);
}

// Options to call `esquery.matches` with.
const ESQUERY_OPTIONS: ESQueryOptions = {
  nodeTypeKey: "type",
  visitorKeys,
  fallback(node: EsqueryNode) {
    // Our visitor keys should cover all AST node types
    throw new Error(`Unknown node type: ${node.type}`);
  },
  matchClass: matchesSelectorClass,
};

// This function is copied from ESLint.
// Implementation here is functionally identical to ESLint's, except for a couple of perf optimizations noted below.
//
// TODO: Does TS-ESLint alter this function in any way to handle TS nodes?
//
// IMPORTANT: This function must be kept in sync with `class` case in `analyzeSelector` below,
// which means that it must be kept in sync with `SelectorClassNodeIds::add`
// in `tasks/ast_tools/src/generators/estree_visit.rs`, which generates `STATEMENT_NODE_TYPE_IDS` etc.
//
// ESLint notes that its implementation is copied from ESQuery, and contains ESQuery's license inline.
// ESLint's implementation is identical to ESQuery's original, except for formatting differences.
// ESLint code: https://github.com/eslint/eslint/blob/eafd727a060131f7fc79b2eb5698d8d27683c3a2/lib/languages/js/index.js#L155-L229
// ESLint license (MIT): https://github.com/eslint/eslint/blob/eafd727a060131f7fc79b2eb5698d8d27683c3a2/LICENSE
// ESQuery code: https://github.com/estools/esquery/blob/6c4f10370606c5a08adfcb5becc8248fb1edad43/esquery.js#L308-L344
// ESQuery license: https://github.com/estools/esquery/blob/6c4f10370606c5a08adfcb5becc8248fb1edad43/license.txt
/**
 * Check if an AST node matches a selector class.
 * @param className - Class name parsed from selector
 * @param node - AST node
 * @param _ancestors - AST node's ancestors
 * @returns `true` if node matches class
 */
function matchesSelectorClass(
  className: string,
  node: EsqueryNode,
  _ancestors: EsqueryNode[],
): boolean {
  // Types don't match exactly.
  // All AST nodes have `parent` property (which `EsqueryNode` doesn't).
  typeAssertIs<ESTreeNode>(node);

  const { type } = node;

  switch (className.toLowerCase()) {
    case "statement":
      if (type.endsWith("Statement")) return true;
    // fallthrough: interface Declaration <: Statement { }

    case "declaration":
      return type.endsWith("Declaration");

    case "pattern":
      if (type.endsWith("Pattern")) return true;
    // fallthrough: interface Expression <: Node, Pattern { }

    case "expression":
      return (
        type.endsWith("Expression")
        || type.endsWith("Literal")
        // ESLint / ESQuery uses `ancestors[0].type` instead of `node.parent.type`.
        // `node.parent.type` is faster, but functionally equivalent.
        || (type === "Identifier" && node.parent.type !== "MetaProperty")
        || type === "MetaProperty"
      );

    case "function":
      return (
        type === "FunctionDeclaration"
        || type === "FunctionExpression"
        || type === "ArrowFunctionExpression"
      );

    default:
      // Should have been caught already when compiling the selector in `analyzeSelector`
      debugAssert(false, `Unknown selector class not caught in \`analyzeSelector\`: ${className}`);
      return false;
  }
}

// Specificity is a combination of:
//
// 1. Identifier count
// 2. Attribute count
// 3. Exit flag (set for exit visit fns)
//
// ESLint stores identifier count and attribute count in separate properties.
// As an optimization, we store them together in a single integer.
// This makes sorting an array of visit fns by specificity faster.
//
// Attribute count takes precedence in sorting, so goes in the higher bits.
//
// V8 stores small integers ("SMI"s) inline in objects, instead of on heap.
// When V8 pointer compression is enabled, SMIs are 31-bit signed integers.
// Here we're using signed integers, so are limited to 30 bits.
//
// We use:
// * 15 bits for identifier count (32767 max)
// * 14 bits for attribute count (16383 max)
// * 1 bit for exit flag.
//
// It seems inconceivable that a selector could exceed these limits.
const IDENTIFIER_COUNT_BITS = 15;
const ATTRIBUTE_COUNT_BITS = 14;

const IDENTIFIER_COUNT_SHIFT = 0;
const ATTRIBUTE_COUNT_SHIFT = IDENTIFIER_COUNT_BITS;
const EXIT_FLAG_SHIFT = IDENTIFIER_COUNT_BITS + ATTRIBUTE_COUNT_BITS;

export const IDENTIFIER_COUNT_INCREMENT = 1 << IDENTIFIER_COUNT_SHIFT;
const ATTRIBUTE_COUNT_INCREMENT = 1 << ATTRIBUTE_COUNT_SHIFT;
export const EXIT_FLAG = 1 << EXIT_FLAG_SHIFT;

const IDENTIFIER_COUNT_MAX = (1 << IDENTIFIER_COUNT_BITS) - 1;
const ATTRIBUTE_COUNT_MAX = (1 << ATTRIBUTE_COUNT_BITS) - 1;

function identifierCount(specificity: number): number {
  return (specificity >> IDENTIFIER_COUNT_SHIFT) & IDENTIFIER_COUNT_MAX;
}

function attributeCount(specificity: number): number {
  return (specificity >> ATTRIBUTE_COUNT_SHIFT) & ATTRIBUTE_COUNT_MAX;
}

// Checks whether an AST node matches a compiled selector.
// Optional `depth` parameter retains call-site compatibility with `(node, 0)` callers.
type Matcher = (node: ESTreeNode, depth?: number) => boolean;

// Parsed selector.
interface Selector {
  // Array of IDs of types this selector matches, or `null` if selector matches all types.
  typeIds: NodeTypeId[] | null;
  // Function which checks if a node matches this selector.
  matcher: Matcher;
  // `true` if selector applies matching beyond just filtering on node type.
  // * `FunctionExpression > Identifier` is complex.
  // * `:matches(FunctionExpression, FunctionDeclaration)` is not complex.
  // Primarily this exists to make simple `:matches` faster.
  isComplex: boolean;
  // Specificity of selector.
  // See comment above `IDENTIFIER_COUNT_BITS` for more details.
  specificity: number;
}

// Bounded cache of parsed `Selector`s.
const MAX_CACHED_SELECTORS = 4096;
const cache: Map<string, Selector> = new Map([]);

const EMPTY_TYPE_IDS_ARRAY: NodeTypeId[] = [];

/**
 * Parse a selector string and return a `Selector` object which represents it.
 *
 * @param key - Selector string e.g. `Program > VariableDeclaration`
 * @returns `Selector` object
 */
export function parseSelector(key: string): Selector {
  // Used cached object if we've parsed this key before
  let selector = cache.get(key);
  if (selector !== undefined) return selector;

  // Parse with `esquery` and analyse
  const esquerySelector = esqueryParse(key);

  selector = {
    typeIds: null,
    matcher: compileMatcher(esquerySelector),
    isComplex: false,
    specificity: 0,
  };
  selector.typeIds = analyzeSelector(esquerySelector, selector);

  // Store in cache for next time
  if (cache.size >= MAX_CACHED_SELECTORS) cache.clear();
  cache.set(key, selector);

  return selector;
}

/**
 * Analyse an `EsquerySelector` to determine:
 *
 * 1. What node types it matches on.
 * 2. Whether it is "simple" or "complex" - "simple" matches a subset of node types without further conditions.
 * 3. It's specificity (number of identifiers and attributes).
 *
 * This function traverses the `EsquerySelector` and calls itself recursively.
 * It returns an array of node type IDs which the selector may match.
 *
 * @param esquerySelector - `EsquerySelector` to analyse.
 * @param selector - `Selector` which has its `isComplex` and `specificity` properties updated.
 * @returns Array of node type IDs the selector matches, or `null` if it matches all nodes.
 */
function analyzeSelector(
  esquerySelector: EsquerySelector,
  selector: Selector,
): NodeTypeId[] | null {
  switch (esquerySelector.type) {
    case "identifier": {
      debugAssert(
        identifierCount(selector.specificity) < IDENTIFIER_COUNT_MAX,
        "Exceeded maximum identifier count in selector",
      );
      selector.specificity += IDENTIFIER_COUNT_INCREMENT;

      const typeId = NODE_TYPE_IDS_MAP.get(esquerySelector.value);
      // If the type is invalid, just treat this selector as not matching any types.
      // But still increment identifier count.
      // This matches ESLint's behavior.
      // Ignore when `typeId >= NODE_TYPES_COUNT` - those are names of CFG events.
      return typeId === undefined || typeId >= NODE_TYPES_COUNT ? EMPTY_TYPE_IDS_ARRAY : [typeId];
    }

    case "not":
      for (
        let i = 0, childSelectors = esquerySelector.selectors, len = childSelectors.length;
        i < len;
        i++
      ) {
        analyzeSelector(childSelectors[i], selector);
      }
      selector.isComplex = true;
      return null;

    case "matches": {
      // OR matcher. Matches a node if any of child selectors matches it.
      let nodeTypes: NodeTypeId[] | null = [];
      for (
        let i = 0, childSelectors = esquerySelector.selectors, len = childSelectors.length;
        i < len;
        i++
      ) {
        const childNodeTypes = analyzeSelector(childSelectors[i], selector);
        if (childNodeTypes === null) {
          nodeTypes = null;
        } else if (nodeTypes !== null) {
          nodeTypes.push(...childNodeTypes);
        }
      }
      if (nodeTypes === null) return null;
      // De-duplicate
      // TODO: Faster way to do this? Sort and then dedupe manually?
      return [...new Set(nodeTypes)];
    }

    case "compound": {
      // AND matcher. Only matches a node if all child selectors match it.
      const childSelectors = esquerySelector.selectors,
        len = childSelectors.length;
      // TODO: Can `childSelectors` have 0 length?
      if (len === 0) return [];

      let nodeTypes: NodeTypeId[] | null = null;
      for (let i = 0; i < len; i++) {
        const childNodeTypes = analyzeSelector(childSelectors[i], selector);

        // If child selector matches all types, does not narrow the types the selector matches
        if (childNodeTypes === null) continue;

        if (nodeTypes === null) {
          // First child selector which matches specific types
          nodeTypes = childNodeTypes;
        } else {
          // Selector only matches intersection of all child selectors.
          // TODO: Could make this faster if `analyzeSelector` always returned an ordered array.
          nodeTypes = childNodeTypes.filter((nodeType) => nodeTypes!.includes(nodeType));
        }
      }
      return nodeTypes;
    }

    case "attribute":
    case "field":
    case "nth-child":
    case "nth-last-child":
      selector.isComplex = true;
      debugAssert(
        attributeCount(selector.specificity) < ATTRIBUTE_COUNT_MAX,
        "Exceeded maximum attribute count in selector",
      );
      selector.specificity += ATTRIBUTE_COUNT_INCREMENT;
      return null;

    case "child":
    case "descendant":
    case "sibling":
    case "adjacent":
      selector.isComplex = true;
      analyzeSelector(esquerySelector.left, selector);
      return analyzeSelector(esquerySelector.right, selector);

    case "class":
      switch (esquerySelector.name.toLowerCase()) {
        case "statement":
          return STATEMENT_NODE_TYPE_IDS;
        case "declaration":
          return DECLARATION_NODE_TYPE_IDS;
        case "pattern":
          // Complex because `Identifier` nodes don't match this class if their parent is a `MetaProperty`
          selector.isComplex = true;
          return PATTERN_NODE_TYPE_IDS;
        case "expression":
          // Complex because `Identifier` nodes don't match this class if their parent is a `MetaProperty`
          selector.isComplex = true;
          return EXPRESSION_NODE_TYPE_IDS;
        case "function":
          return FUNCTION_NODE_TYPE_IDS;
        default:
          throw new Error(`Invalid class in selector: \`:${esquerySelector.name}\``);
      }

    case "wildcard":
      return null;

    default:
      selector.isComplex = true;
      return null;
  }
}

/**
 * Wrap a visit function so it's only called if the provided selector matcher matches the AST node.
 *
 * IMPORTANT: Selector matching will only be correct if `ancestors` from `generated/walk.js`
 * contains the ancestors of the AST node passed to the returned visit function.
 * Therefore, the returned visit function can only be called during AST traversal.
 *
 * @param visitFn - Visit function to wrap
 * @param matcher - Selector matcher from `parseSelector`
 * @returns Wrapped visit function
 */
export function wrapVisitFnWithSelectorMatch(visitFn: VisitFn, matcher: Matcher): VisitFn {
  return (node: Node) => {
    typeAssertIs<ESTreeNode>(node);
    if (matcher(node)) visitFn(node);
  };
}

const EMPTY_ANCESTRY: EsqueryNode[] = [];
const VISITOR_KEYS: Readonly<Record<string, readonly string[] | undefined>> = visitorKeys;

const TYPE_NAMES_BY_LOWERCASE = new Map<string, string>();
for (const [name, typeId] of NODE_TYPE_IDS_MAP) {
  if (typeId < NODE_TYPES_COUNT) {
    TYPE_NAMES_BY_LOWERCASE.set(name.toLowerCase(), name);
  }
}

function getPath(node: unknown, path: string[]): unknown {
  let cur: unknown = node;
  for (let i = 0; i < path.length; i++) {
    if (cur == null) return cur;
    typeAssertIs<Record<string, unknown>>(cur);
    cur = cur[path[i]];
  }
  return cur;
}

// Copied from esquery's inPath
function isInPath(node: ESTreeNode, ancestor: unknown, path: string[], fromIndex: number): boolean {
  let current = ancestor;
  for (let i = fromIndex; i < path.length; i++) {
    if (current == null) return false;
    typeAssertIs<Record<string, unknown>>(current);
    const field = current[path[i]];
    if (Array.isArray(field)) {
      for (let j = 0; j < field.length; j++) {
        if (isInPath(node, field[j], path, i + 1)) return true;
      }
      return false;
    }
    current = field;
  }
  return node === current;
}

function matchField(node: ESTreeNode, path: string[]): boolean {
  let anc: ESTreeNode | null = node;
  for (let i = 0; i < path.length; i++) {
    anc = anc.parent;
    if (anc == null) return false;
  }
  return isInPath(node, anc, path, 0);
}

function matchAncestor(node: ESTreeNode, matcher: Matcher): boolean {
  for (let p: ESTreeNode | null = node.parent; p != null; p = p.parent) {
    if (matcher(p)) return true;
  }
  return false;
}

function isAstNode(value: unknown): value is ESTreeNode {
  return (
    value !== null && typeof value === "object" && "type" in value && typeof value.type === "string"
  );
}

function matchHasSimple(root: ESTreeNode, matcher: Matcher): boolean {
  const stack: ESTreeNode[] = [root];
  for (let cur = stack.pop(); cur !== undefined; cur = stack.pop()) {
    if (matcher(cur)) return true;
    const keys = VISITOR_KEYS[cur.type];
    if (keys === undefined) throw new Error(`Unknown node type: ${cur.type}`);
    const record: unknown = cur;
    typeAssertIs<Record<string, unknown>>(record);
    for (let i = keys.length - 1; i >= 0; i--) {
      const child = record[keys[i]];
      if (child == null) continue;
      if (Array.isArray(child)) {
        for (let j = child.length - 1; j >= 0; j--) {
          const elem: unknown = child[j];
          if (isAstNode(elem)) stack.push(elem);
        }
      } else if (isAstNode(child)) {
        stack.push(child);
      }
    }
  }
  return false;
}

function isContextFreeSelector(sel: EsquerySelector): boolean {
  switch (sel.type) {
    case "wildcard":
    case "identifier":
    case "class":
    case "attribute":
      return true;
    case "matches":
    case "not":
    case "compound":
      return sel.selectors.every(isContextFreeSelector);
    default:
      return false;
  }
}

function esqueryHas(node: ESTreeNode, sel: EsquerySelector): boolean {
  typeAssertIs<EsqueryNode>(node);
  return esqueryMatches(node, sel, EMPTY_ANCESTRY, ESQUERY_OPTIONS);
}

function esqueryRoot(node: ESTreeNode, sel: EsquerySelector): boolean {
  if (ancestors.length === 0 && node.parent != null) {
    return esqueryNonRoot(node, sel);
  }
  const ancestry: unknown = ancestors;
  typeAssertIs<EsqueryNode>(node);
  typeAssertIs<EsqueryNode[]>(ancestry);
  return esqueryMatches(node, sel, ancestry, ESQUERY_OPTIONS);
}

function esqueryNonRoot(node: ESTreeNode, sel: EsquerySelector): boolean {
  const ancestry: EsqueryNode[] = [];
  for (let p: ESTreeNode | null = node.parent; p != null; p = p.parent) {
    typeAssertIs<EsqueryNode>(p);
    ancestry.push(p);
  }
  typeAssertIs<EsqueryNode>(node);
  return esqueryMatches(node, sel, ancestry, ESQUERY_OPTIONS);
}

const RUNTIME_HELPERS = {
  getPath,
  matchField,
  matchAncestor,
  matchHasSimple,
  esqueryHas,
  esqueryRoot,
  esqueryNonRoot,
};

function selectorCost(selector: EsquerySelector): number {
  switch (selector.type) {
    case "wildcard":
    case "identifier":
    case "class":
      return 0;
    case "attribute":
      return 1;
    case "field":
    case "nth-child":
    case "nth-last-child":
      return 2;
    case "child":
      return 3;
    case "descendant":
    case "sibling":
    case "adjacent":
      return 4;
    case "has":
      return 5;
    case "matches":
    case "not":
    case "compound": {
      let max = 0;
      for (let i = 0; i < selector.selectors.length; i++) {
        const cost = selectorCost(selector.selectors[i]);
        if (cost > max) max = cost;
      }
      return max;
    }
    default:
      return 4;
  }
}

/**
 * Compile an `EsquerySelector` tree into a single flat JS function `(node) => boolean`.
 *
 * Attribute lookups, comparisons, compound/matches logic, and `.parent` hops are inlined directly,
 * avoiding intermediate string allocations and `esquery.matches` fallbacks on common AST selectors.
 */
function compileMatcher(rootSelector: EsquerySelector, isRoot = true): Matcher {
  let tempCount = 0;
  const temps: string[] = [];
  const ctxValues: unknown[] = [];

  function allocTemp(): string {
    const name = `_t${tempCount++}`;
    temps.push(name);
    return name;
  }

  function addCtx(val: unknown): string {
    const idx = ctxValues.length;
    ctxValues.push(val);
    return `c[${idx}]`;
  }

  function emitPath(nodeVar: string, parts: string[]): string {
    if (parts.length === 1) {
      return `${nodeVar}[${JSON.stringify(parts[0])}]`;
    }
    if (parts.length === 2) {
      const t = allocTemp();
      return `((${t}=${nodeVar}[${JSON.stringify(parts[0])}])==null?${t}:${t}[${JSON.stringify(parts[1])}])`;
    }
    if (parts.length === 3) {
      const t = allocTemp();
      return `((${t}=${nodeVar}[${JSON.stringify(parts[0])}])==null?${t}:(${t}=${t}[${JSON.stringify(parts[1])}])==null?${t}:${t}[${JSON.stringify(parts[2])}])`;
    }
    const pRef = addCtx(parts);
    return `rt.getPath(${nodeVar},${pRef})`;
  }

  function emitAttribute(
    sel: Extract<EsquerySelector, { type: "attribute" }>,
    nodeVar: string,
  ): string {
    const parts = String(sel.name).split(".");
    const valExpr = emitPath(nodeVar, parts);
    const op = sel.operator;
    if (op === undefined) {
      return `(${valExpr}!=null)`;
    }
    const valNode = sel.value;
    if (valNode === undefined) {
      throw new Error(`Missing selector value for operator: ${String(op)}`);
    }
    if (op === "=" || op === "!=") {
      const valType: string = valNode.type;
      if (valNode.type === "regexp") {
        const reRef = addCtx(valNode.value);
        if (op === "=") {
          const v = allocTemp();
          return `((${v}=${valExpr}),typeof ${v}==="string"&&${reRef}.test(${v}))`;
        }
        return `(!${reRef}.test(${valExpr}))`;
      }
      if (valNode.type === "type") {
        const expected = JSON.stringify(valNode.value);
        return `(typeof ${valExpr}${op === "=" ? "===" : "!=="}${expected})`;
      }
      if (valNode.type === "literal") {
        const raw: unknown = valNode.value;
        const v = allocTemp();
        let eq: string;
        if (typeof raw === "string") {
          const strLit = JSON.stringify(raw);
          eq = `((${v}=${valExpr}),typeof ${v}==="string"?${v}===${strLit}:${v}===void 0?${raw === "undefined"}:${v}===null?${raw === "null"}:\`\${${v}}\`===${strLit})`;
        } else if (typeof raw === "number") {
          if (Number.isNaN(raw)) {
            eq = `((${v}=${valExpr}),Number.isNaN(${v})||(${v}!=null&&\`\${${v}}\`==="NaN"))`;
          } else {
            const strLit = JSON.stringify(`${raw}`);
            eq = `((${v}=${valExpr}),typeof ${v}==="number"?${v}===${raw}:${v}==null?false:\`\${${v}}\`===${strLit})`;
          }
        } else if (typeof raw === "boolean") {
          const strLit = JSON.stringify(`${raw}`);
          eq = `((${v}=${valExpr}),typeof ${v}==="boolean"?${v}===${raw}:${v}==null?false:\`\${${v}}\`===${strLit})`;
        } else if (raw === null) {
          eq = `((${v}=${valExpr}),${v}===null?true:${v}===void 0?false:\`\${${v}}\`==="null")`;
        } else {
          throw new Error(`Unsupported selector literal type: ${typeof raw}`);
        }
        return op === "=" ? eq : `(!${eq})`;
      }
      throw new Error(`Unknown selector value type: ${valType}`);
    }
    if (op === "<=" || op === "<" || op === ">" || op === ">=") {
      const rhsRaw: unknown = valNode.value;
      const rhs =
        (typeof rhsRaw === "number" && Number.isFinite(rhsRaw))
        || typeof rhsRaw === "string"
        || typeof rhsRaw === "boolean"
          ? JSON.stringify(rhsRaw)
          : addCtx(rhsRaw);
      return `(${valExpr}${op}${rhs})`;
    }
    throw new Error(`Unknown operator: ${String(op)}`);
  }

  function emitClass(name: string, nodeVar: string): string {
    switch (name.toLowerCase()) {
      case "statement":
        return `(${nodeVar}.type.endsWith("Statement")||${nodeVar}.type.endsWith("Declaration"))`;
      case "declaration":
        return `${nodeVar}.type.endsWith("Declaration")`;
      case "function":
        return `(${nodeVar}.type==="FunctionDeclaration"||${nodeVar}.type==="FunctionExpression"||${nodeVar}.type==="ArrowFunctionExpression")`;
      case "expression":
        return `(${nodeVar}.type.endsWith("Expression")||${nodeVar}.type.endsWith("Literal")||(${nodeVar}.type==="Identifier"&&${nodeVar}.parent?.type!=="MetaProperty")||${nodeVar}.type==="MetaProperty")`;
      case "pattern":
        return `(${nodeVar}.type.endsWith("Pattern")||${nodeVar}.type.endsWith("Expression")||${nodeVar}.type.endsWith("Literal")||(${nodeVar}.type==="Identifier"&&${nodeVar}.parent?.type!=="MetaProperty")||${nodeVar}.type==="MetaProperty")`;
      default:
        // Invalid class name is reported by `analyzeSelector` right after `compileMatcher`
        return "false";
    }
  }

  function emit(sel: EsquerySelector, nodeVar: string, isRoot: boolean): string {
    switch (sel.type) {
      case "wildcard":
        return "true";
      case "identifier": {
        const typeName = TYPE_NAMES_BY_LOWERCASE.get(sel.value.toLowerCase());
        return typeName === undefined ? "false" : `(${nodeVar}.type===${JSON.stringify(typeName)})`;
      }
      case "class":
        return emitClass(sel.name, nodeVar);
      case "attribute":
        return emitAttribute(sel, nodeVar);
      case "field": {
        const path = sel.name.split(".");
        if (path.length === 1) {
          const p = allocTemp();
          const f = allocTemp();
          return `((${p}=${nodeVar}.parent)!=null&&((${f}=${p}[${JSON.stringify(path[0])}])===${nodeVar}||(Array.isArray(${f})&&${f}.includes(${nodeVar}))))`;
        }
        const pathRef = addCtx(path);
        return `rt.matchField(${nodeVar},${pathRef})`;
      }
      case "matches": {
        if (sel.selectors.length === 0) return "false";
        if (sel.selectors.length === 1) return emit(sel.selectors[0], nodeVar, isRoot);
        return `(${sel.selectors.map((s) => emit(s, nodeVar, isRoot)).join("||")})`;
      }
      case "not": {
        if (sel.selectors.length === 0) return "true";
        return `!(${sel.selectors.map((s) => emit(s, nodeVar, isRoot)).join("||")})`;
      }
      case "compound": {
        if (sel.selectors.length === 0) return "true";
        const sorted = sel.selectors.toSorted((a, b) => selectorCost(a) - selectorCost(b));
        return `(${sorted.map((s) => emit(s, nodeVar, isRoot)).join("&&")})`;
      }
      case "child": {
        const p = allocTemp();
        const right = emit(sel.right, nodeVar, isRoot);
        const left = emit(sel.left, p, false);
        return `(${right}&&(${p}=${nodeVar}.parent)!=null&&${left})`;
      }
      case "descendant": {
        const right = emit(sel.right, nodeVar, isRoot);
        const leftFn = compileMatcher(sel.left, false);
        const fnRef = addCtx(leftFn);
        return `(${right}&&rt.matchAncestor(${nodeVar},${fnRef}))`;
      }
      case "has": {
        if (sel.selectors.length === 0) return "false";
        if (sel.selectors.every(isContextFreeSelector)) {
          const innerSelector: EsquerySelector =
            sel.selectors.length === 1
              ? sel.selectors[0]
              : { type: "matches", selectors: sel.selectors };
          const innerMatcher = compileMatcher(innerSelector, false);
          const fnRef = addCtx(innerMatcher);
          return `rt.matchHasSimple(${nodeVar},${fnRef})`;
        }
        const selRef = addCtx(sel);
        return `rt.esqueryHas(${nodeVar},${selRef})`;
      }
      default: {
        const selRef = addCtx(sel);
        return isRoot
          ? `rt.esqueryRoot(${nodeVar},${selRef})`
          : `rt.esqueryNonRoot(${nodeVar},${selRef})`;
      }
    }
  }

  const expr = emit(rootSelector, "node", isRoot);
  const varDecl = temps.length > 0 ? `var ${temps.join(",")};` : "";
  // oxlint-disable-next-line typescript-eslint/no-implied-eval
  const factory: unknown = new Function("rt", "c", `return (node)=>{${varDecl}return ${expr};};`);
  typeAssertIs<(rt: typeof RUNTIME_HELPERS, c: unknown[]) => Matcher>(factory);
  return factory(RUNTIME_HELPERS, ctxValues);
}
