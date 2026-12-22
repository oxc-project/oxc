// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/estree_visit.rs`.

export { walkProgram };

export const ancestors = [];

/**
 * Check that `ancestors` array is kept in sync with traversal.
 * This function is only included in debug build. Minifier will remove it in release build.
 */
function debugCheckAncestorsOnExit(lenBefore, node) {
  if (!DEBUG) return;
  if (ancestors.length !== lenBefore)
    throw Error(
      `\`ancestors\` is out of sync with traversal. Its length has changed from ${lenBefore} to ${ancestors.length} while visiting children of \`${node.type}\`.`,
    );
}

function walkNode(node, visitors) {
  let len;
  if (node == null) return;
  if (Array.isArray(node)) {
    len = node.length;
    for (let i = 0; i < len; i++) walkNode(node[i], visitors);
  } else
    switch (node.type) {
      case "DebuggerStatement":
        visitors = visitors[0];
        visitors !== null && visitors(node);
        break;
      case "EmptyStatement":
        visitors = visitors[1];
        visitors !== null && visitors(node);
        break;
      case "Literal":
        visitors = visitors[2];
        visitors !== null && visitors(node);
        break;
      case "PrivateIdentifier":
        visitors = visitors[3];
        visitors !== null && visitors(node);
        break;
      case "Super":
        visitors = visitors[4];
        visitors !== null && visitors(node);
        break;
      case "TemplateElement":
        visitors = visitors[5];
        visitors !== null && visitors(node);
        break;
      case "ThisExpression":
        visitors = visitors[6];
        visitors !== null && visitors(node);
        break;
      case "JSXClosingFragment":
        visitors = visitors[7];
        visitors !== null && visitors(node);
        break;
      case "JSXEmptyExpression":
        visitors = visitors[8];
        visitors !== null && visitors(node);
        break;
      case "JSXIdentifier":
        visitors = visitors[9];
        visitors !== null && visitors(node);
        break;
      case "JSXOpeningFragment":
        visitors = visitors[10];
        visitors !== null && visitors(node);
        break;
      case "JSXText":
        visitors = visitors[11];
        visitors !== null && visitors(node);
        break;
      case "TSAnyKeyword":
        visitors = visitors[12];
        visitors !== null && visitors(node);
        break;
      case "TSBigIntKeyword":
        visitors = visitors[13];
        visitors !== null && visitors(node);
        break;
      case "TSBooleanKeyword":
        visitors = visitors[14];
        visitors !== null && visitors(node);
        break;
      case "TSIntrinsicKeyword":
        visitors = visitors[15];
        visitors !== null && visitors(node);
        break;
      case "TSJSDocUnknownType":
        visitors = visitors[16];
        visitors !== null && visitors(node);
        break;
      case "TSNeverKeyword":
        visitors = visitors[17];
        visitors !== null && visitors(node);
        break;
      case "TSNullKeyword":
        visitors = visitors[18];
        visitors !== null && visitors(node);
        break;
      case "TSNumberKeyword":
        visitors = visitors[19];
        visitors !== null && visitors(node);
        break;
      case "TSObjectKeyword":
        visitors = visitors[20];
        visitors !== null && visitors(node);
        break;
      case "TSStringKeyword":
        visitors = visitors[21];
        visitors !== null && visitors(node);
        break;
      case "TSSymbolKeyword":
        visitors = visitors[22];
        visitors !== null && visitors(node);
        break;
      case "TSThisType":
        visitors = visitors[23];
        visitors !== null && visitors(node);
        break;
      case "TSUndefinedKeyword":
        visitors = visitors[24];
        visitors !== null && visitors(node);
        break;
      case "TSUnknownKeyword":
        visitors = visitors[25];
        visitors !== null && visitors(node);
        break;
      case "TSVoidKeyword":
        visitors = visitors[26];
        visitors !== null && visitors(node);
        break;
      case "AccessorProperty":
        {
          len = visitors[27];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.key, visitors);
          walkNode(node.typeAnnotation, visitors);
          walkNode(node.value, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ArrayExpression":
        {
          len = visitors[28];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.elements, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ArrayPattern":
        {
          len = visitors[29];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.elements, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ArrowFunctionExpression":
        {
          len = visitors[30];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.typeParameters, visitors);
          walkNode(node.params, visitors);
          walkNode(node.returnType, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "AssignmentExpression":
        {
          len = visitors[31];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.left, visitors);
          walkNode(node.right, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "AssignmentPattern":
        {
          len = visitors[32];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.left, visitors);
          walkNode(node.right, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "AwaitExpression":
        {
          len = visitors[33];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.argument, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "BinaryExpression":
        {
          len = visitors[34];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.left, visitors);
          walkNode(node.right, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "BlockStatement":
        {
          len = visitors[35];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "BreakStatement":
        {
          len = visitors[36];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.label, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "CallExpression":
        {
          len = visitors[37];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.callee, visitors);
          walkNode(node.typeArguments, visitors);
          walkNode(node.arguments, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "CatchClause":
        {
          len = visitors[38];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.param, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ChainExpression":
        {
          len = visitors[39];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ClassBody":
        {
          len = visitors[40];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ClassDeclaration":
        {
          len = visitors[41];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.id, visitors);
          walkNode(node.typeParameters, visitors);
          walkNode(node.superClass, visitors);
          walkNode(node.superTypeArguments, visitors);
          walkNode(node.implements, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ClassExpression":
        {
          len = visitors[42];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.id, visitors);
          walkNode(node.typeParameters, visitors);
          walkNode(node.superClass, visitors);
          walkNode(node.superTypeArguments, visitors);
          walkNode(node.implements, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ConditionalExpression":
        {
          len = visitors[43];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.test, visitors);
          walkNode(node.consequent, visitors);
          walkNode(node.alternate, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ContinueStatement":
        {
          len = visitors[44];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.label, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "Decorator":
        {
          len = visitors[45];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "DoWhileStatement":
        {
          len = visitors[46];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.body, visitors);
          walkNode(node.test, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ExportAllDeclaration":
        {
          len = visitors[47];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.exported, visitors);
          walkNode(node.source, visitors);
          walkNode(node.attributes, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ExportDefaultDeclaration":
        {
          len = visitors[48];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.declaration, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ExportNamedDeclaration":
        {
          len = visitors[49];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.declaration, visitors);
          walkNode(node.specifiers, visitors);
          walkNode(node.source, visitors);
          walkNode(node.attributes, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ExportSpecifier":
        {
          len = visitors[50];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.local, visitors);
          walkNode(node.exported, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ExpressionStatement":
        {
          len = visitors[51];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ForInStatement":
        {
          len = visitors[52];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.left, visitors);
          walkNode(node.right, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ForOfStatement":
        {
          len = visitors[53];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.left, visitors);
          walkNode(node.right, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ForStatement":
        {
          len = visitors[54];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.init, visitors);
          walkNode(node.test, visitors);
          walkNode(node.update, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "FunctionDeclaration":
        {
          len = visitors[55];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.typeParameters, visitors);
          walkNode(node.params, visitors);
          walkNode(node.returnType, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "FunctionExpression":
        {
          len = visitors[56];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.typeParameters, visitors);
          walkNode(node.params, visitors);
          walkNode(node.returnType, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "Identifier":
        {
          len = visitors[57];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "IfStatement":
        {
          len = visitors[58];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.test, visitors);
          walkNode(node.consequent, visitors);
          walkNode(node.alternate, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ImportAttribute":
        {
          len = visitors[59];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.key, visitors);
          walkNode(node.value, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ImportDeclaration":
        {
          len = visitors[60];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.specifiers, visitors);
          walkNode(node.source, visitors);
          walkNode(node.attributes, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ImportDefaultSpecifier":
        {
          len = visitors[61];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.local, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ImportExpression":
        {
          len = visitors[62];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.source, visitors);
          walkNode(node.options, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ImportNamespaceSpecifier":
        {
          len = visitors[63];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.local, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ImportSpecifier":
        {
          len = visitors[64];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.imported, visitors);
          walkNode(node.local, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "LabeledStatement":
        {
          len = visitors[65];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.label, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "LogicalExpression":
        {
          len = visitors[66];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.left, visitors);
          walkNode(node.right, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "MemberExpression":
        {
          len = visitors[67];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.object, visitors);
          walkNode(node.property, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "MetaProperty":
        {
          len = visitors[68];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.meta, visitors);
          walkNode(node.property, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "MethodDefinition":
        {
          len = visitors[69];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.key, visitors);
          walkNode(node.value, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "NewExpression":
        {
          len = visitors[70];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.callee, visitors);
          walkNode(node.typeArguments, visitors);
          walkNode(node.arguments, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ObjectExpression":
        {
          len = visitors[71];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.properties, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ObjectPattern":
        {
          len = visitors[72];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.properties, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ParenthesizedExpression":
        {
          len = visitors[73];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "Program":
        walkProgram(node, visitors);
        break;
      case "Property":
        {
          len = visitors[75];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.key, visitors);
          walkNode(node.value, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "PropertyDefinition":
        {
          len = visitors[76];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.key, visitors);
          walkNode(node.typeAnnotation, visitors);
          walkNode(node.value, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "RestElement":
        {
          len = visitors[77];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.argument, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ReturnStatement":
        {
          len = visitors[78];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.argument, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "SequenceExpression":
        {
          len = visitors[79];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.expressions, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "SpreadElement":
        {
          len = visitors[80];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.argument, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "StaticBlock":
        {
          len = visitors[81];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "SwitchCase":
        {
          len = visitors[82];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.test, visitors);
          walkNode(node.consequent, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "SwitchStatement":
        {
          len = visitors[83];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.discriminant, visitors);
          walkNode(node.cases, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TaggedTemplateExpression":
        {
          len = visitors[84];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.tag, visitors);
          walkNode(node.typeArguments, visitors);
          walkNode(node.quasi, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TemplateLiteral":
        {
          len = visitors[85];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.quasis, visitors);
          walkNode(node.expressions, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "ThrowStatement":
        {
          len = visitors[86];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.argument, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TryStatement":
        {
          len = visitors[87];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.block, visitors);
          walkNode(node.handler, visitors);
          walkNode(node.finalizer, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "UnaryExpression":
        {
          len = visitors[88];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          len = DEBUG ? ancestors.length : 0;
          walkNode(node.argument, visitors);
          debugCheckAncestorsOnExit(len, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "UpdateExpression":
        {
          len = visitors[89];
          let exit = null,
            enter;
          if (len !== null) {
            ({ enter, exit } = len);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.argument, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "V8IntrinsicExpression":
        {
          let enterExit = visitors[90],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.name, visitors);
          walkNode(node.arguments, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "VariableDeclaration":
        {
          let enterExit = visitors[91],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.declarations, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "VariableDeclarator":
        {
          let enterExit = visitors[92],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.init, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "WhileStatement":
        {
          let enterExit = visitors[93],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.test, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "WithStatement":
        {
          let enterExit = visitors[94],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.object, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "YieldExpression":
        {
          let enterExit = visitors[95],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.argument, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "JSXAttribute":
        {
          let enterExit = visitors[96],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.name, visitors);
          walkNode(node.value, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "JSXClosingElement":
        {
          let enterExit = visitors[97],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.name, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "JSXElement":
        {
          let enterExit = visitors[98],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.openingElement, visitors);
          walkNode(node.children, visitors);
          walkNode(node.closingElement, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "JSXExpressionContainer":
        {
          let enterExit = visitors[99],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "JSXFragment":
        {
          let enterExit = visitors[100],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.openingFragment, visitors);
          walkNode(node.children, visitors);
          walkNode(node.closingFragment, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "JSXMemberExpression":
        {
          let enterExit = visitors[101],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.object, visitors);
          walkNode(node.property, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "JSXNamespacedName":
        {
          let enterExit = visitors[102],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.namespace, visitors);
          walkNode(node.name, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "JSXOpeningElement":
        {
          let enterExit = visitors[103],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.name, visitors);
          walkNode(node.typeArguments, visitors);
          walkNode(node.attributes, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "JSXSpreadAttribute":
        {
          let enterExit = visitors[104],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.argument, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "JSXSpreadChild":
        {
          let enterExit = visitors[105],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSAbstractAccessorProperty":
        {
          let enterExit = visitors[106],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.key, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSAbstractMethodDefinition":
        {
          let enterExit = visitors[107],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.key, visitors);
          walkNode(node.value, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSAbstractPropertyDefinition":
        {
          let enterExit = visitors[108],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.key, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSArrayType":
        {
          let enterExit = visitors[109],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.elementType, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSAsExpression":
        {
          let enterExit = visitors[110],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSCallSignatureDeclaration":
        {
          let enterExit = visitors[111],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeParameters, visitors);
          walkNode(node.params, visitors);
          walkNode(node.returnType, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSClassImplements":
        {
          let enterExit = visitors[112],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          walkNode(node.typeArguments, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSConditionalType":
        {
          let enterExit = visitors[113],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.checkType, visitors);
          walkNode(node.extendsType, visitors);
          walkNode(node.trueType, visitors);
          walkNode(node.falseType, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSConstructSignatureDeclaration":
        {
          let enterExit = visitors[114],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeParameters, visitors);
          walkNode(node.params, visitors);
          walkNode(node.returnType, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSConstructorType":
        {
          let enterExit = visitors[115],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeParameters, visitors);
          walkNode(node.params, visitors);
          walkNode(node.returnType, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSDeclareFunction":
        {
          let enterExit = visitors[116],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.typeParameters, visitors);
          walkNode(node.params, visitors);
          walkNode(node.returnType, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSEmptyBodyFunctionExpression":
        {
          let enterExit = visitors[117],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.typeParameters, visitors);
          walkNode(node.params, visitors);
          walkNode(node.returnType, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSEnumBody":
        {
          let enterExit = visitors[118],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.members, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSEnumDeclaration":
        {
          let enterExit = visitors[119],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSEnumMember":
        {
          let enterExit = visitors[120],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.initializer, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSExportAssignment":
        {
          let enterExit = visitors[121],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSExternalModuleReference":
        {
          let enterExit = visitors[122],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSFunctionType":
        {
          let enterExit = visitors[123],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeParameters, visitors);
          walkNode(node.params, visitors);
          walkNode(node.returnType, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSImportEqualsDeclaration":
        {
          let enterExit = visitors[124],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.moduleReference, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSImportType":
        {
          let enterExit = visitors[125],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.source, visitors);
          walkNode(node.options, visitors);
          walkNode(node.qualifier, visitors);
          walkNode(node.typeArguments, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSIndexSignature":
        {
          let enterExit = visitors[126],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.parameters, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSIndexedAccessType":
        {
          let enterExit = visitors[127],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.objectType, visitors);
          walkNode(node.indexType, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSInferType":
        {
          let enterExit = visitors[128],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeParameter, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSInstantiationExpression":
        {
          let enterExit = visitors[129],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          walkNode(node.typeArguments, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSInterfaceBody":
        {
          let enterExit = visitors[130],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSInterfaceDeclaration":
        {
          let enterExit = visitors[131],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.typeParameters, visitors);
          walkNode(node.extends, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSInterfaceHeritage":
        {
          let enterExit = visitors[132],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          walkNode(node.typeArguments, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSIntersectionType":
        {
          let enterExit = visitors[133],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.types, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSJSDocNonNullableType":
        {
          let enterExit = visitors[134],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSJSDocNullableType":
        {
          let enterExit = visitors[135],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSLiteralType":
        {
          let enterExit = visitors[136],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.literal, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSMappedType":
        {
          let enterExit = visitors[137],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.key, visitors);
          walkNode(node.constraint, visitors);
          walkNode(node.nameType, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSMethodSignature":
        {
          let enterExit = visitors[138],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.key, visitors);
          walkNode(node.typeParameters, visitors);
          walkNode(node.params, visitors);
          walkNode(node.returnType, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSModuleBlock":
        {
          let enterExit = visitors[139],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSModuleDeclaration":
        {
          let enterExit = visitors[140],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.attributes, visitors);
          walkNode(node.body, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSNamedTupleMember":
        {
          let enterExit = visitors[141],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.label, visitors);
          walkNode(node.elementType, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSNamespaceExportDeclaration":
        {
          let enterExit = visitors[142],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSNonNullExpression":
        {
          let enterExit = visitors[143],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSOptionalType":
        {
          let enterExit = visitors[144],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSParameterProperty":
        {
          let enterExit = visitors[145],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.decorators, visitors);
          walkNode(node.parameter, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSParenthesizedType":
        {
          let enterExit = visitors[146],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSPropertySignature":
        {
          let enterExit = visitors[147],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.key, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSQualifiedName":
        {
          let enterExit = visitors[148],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.left, visitors);
          walkNode(node.right, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSRestType":
        {
          let enterExit = visitors[149],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSSatisfiesExpression":
        {
          let enterExit = visitors[150],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.expression, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTemplateLiteralType":
        {
          let enterExit = visitors[151],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.quasis, visitors);
          walkNode(node.types, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTupleType":
        {
          let enterExit = visitors[152],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.elementTypes, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypeAliasDeclaration":
        {
          let enterExit = visitors[153],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.id, visitors);
          walkNode(node.typeParameters, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypeAnnotation":
        {
          let enterExit = visitors[154],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypeAssertion":
        {
          let enterExit = visitors[155],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeAnnotation, visitors);
          walkNode(node.expression, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypeLiteral":
        {
          let enterExit = visitors[156],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.members, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypeOperator":
        {
          let enterExit = visitors[157],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypeParameter":
        {
          let enterExit = visitors[158],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.name, visitors);
          walkNode(node.constraint, visitors);
          walkNode(node.default, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypeParameterDeclaration":
        {
          let enterExit = visitors[159],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.params, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypeParameterInstantiation":
        {
          let enterExit = visitors[160],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.params, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypePredicate":
        {
          let enterExit = visitors[161],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.parameterName, visitors);
          walkNode(node.typeAnnotation, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypeQuery":
        {
          let enterExit = visitors[162],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.exprName, visitors);
          walkNode(node.typeArguments, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSTypeReference":
        {
          let enterExit = visitors[163],
            exit = null,
            enter;
          if (enterExit !== null) {
            ({ enter, exit } = enterExit);
            enter !== null && enter(node);
          }
          ancestors.unshift(node);
          let ancestorsLen = DEBUG ? ancestors.length : 0;
          walkNode(node.typeName, visitors);
          walkNode(node.typeArguments, visitors);
          debugCheckAncestorsOnExit(ancestorsLen, node);
          ancestors.shift();
          exit !== null && exit(node);
        }
        break;
      case "TSUnionType": {
        let enterExit = visitors[164],
          exit = null,
          enter;
        if (enterExit !== null) {
          ({ enter, exit } = enterExit);
          enter !== null && enter(node);
        }
        ancestors.unshift(node);
        let ancestorsLen = DEBUG ? ancestors.length : 0;
        walkNode(node.types, visitors);
        debugCheckAncestorsOnExit(ancestorsLen, node);
        ancestors.shift();
        exit !== null && exit(node);
      }
    }
}

function walkProgram(node, visitors) {
  let enterExit = visitors[74],
    exit = null,
    enter;
  if (enterExit !== null) {
    ({ enter, exit } = enterExit);
    enter !== null && enter(node);
  }
  ancestors.unshift(node);
  enterExit = DEBUG ? ancestors.length : 0;
  walkNode(node.body, visitors);
  debugCheckAncestorsOnExit(enterExit, node);
  ancestors.shift();
  exit !== null && exit(node);
}
