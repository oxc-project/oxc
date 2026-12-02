import type { Plugin, Rule } from "#oxlint/plugins";

// Check that missing optional AST nodes are `undefined` (not `null`) in the AST
// given to JS plugins, matching `@typescript-eslint/parser`.
// https://github.com/oxc-project/oxc/issues/30678
const rule: Rule = {
  create(context) {
    function report(label: string, value: unknown, node: any) {
      context.report({ message: `${label} is ${value}`, node });
    }

    return {
      CallExpression(node) {
        report("CallExpression.typeArguments", node.typeArguments, node);
      },
      NewExpression(node) {
        report("NewExpression.typeArguments", node.typeArguments, node);
      },
      TaggedTemplateExpression(node) {
        report("TaggedTemplateExpression.typeArguments", node.typeArguments, node);
      },
      FunctionDeclaration(node) {
        report("FunctionDeclaration.typeParameters", node.typeParameters, node);
        report("FunctionDeclaration.returnType", node.returnType, node);
      },
      ArrowFunctionExpression(node) {
        report("ArrowFunctionExpression.typeParameters", node.typeParameters, node);
        report("ArrowFunctionExpression.returnType", node.returnType, node);
      },
      ExpressionStatement(node) {
        report("ExpressionStatement.directive", node.directive, node);
      },
      ClassDeclaration(node) {
        report("ClassDeclaration.typeParameters", node.typeParameters, node);
        report("ClassDeclaration.superTypeArguments", node.superTypeArguments, node);
      },
      MethodDefinition(node) {
        report("MethodDefinition.accessibility", node.accessibility, node);
      },
      PropertyDefinition(node) {
        report("PropertyDefinition.accessibility", node.accessibility, node);
        report("PropertyDefinition.typeAnnotation", node.typeAnnotation, node);
      },
      TSEnumMember(node) {
        report("TSEnumMember.initializer", node.initializer, node);
      },
      TSTypeAliasDeclaration(node) {
        report("TSTypeAliasDeclaration.typeParameters", node.typeParameters, node);
      },
      TSTypeParameter(node) {
        report("TSTypeParameter.constraint", node.constraint, node);
        report("TSTypeParameter.default", node.default, node);
      },
      TSMethodSignature(node) {
        report("TSMethodSignature.typeParameters", node.typeParameters, node);
        report("TSMethodSignature.accessibility", node.accessibility, node);
      },
      TSIndexSignature(node) {
        report("TSIndexSignature.accessibility", node.accessibility, node);
      },
      RestElement(node) {
        report("RestElement.typeAnnotation", node.typeAnnotation, node);
        report("RestElement.value", node.value, node);
      },
      Identifier(node) {
        if (node.name === "typedIdentifier") {
          report("Identifier.typeAnnotation", node.typeAnnotation, node);
        }
      },
      ObjectPattern(node) {
        report("ObjectPattern.typeAnnotation", node.typeAnnotation, node);
      },
      // Control: core ESTree optional fields stay `null`, matching TS-ESTree
      ForStatement(node) {
        report("ForStatement.init", node.init, node);
        report("ForStatement.test", node.test, node);
        report("ForStatement.update", node.update, node);
      },
      FunctionExpression(node) {
        report("FunctionExpression.id", node.id, node);
      },
      CatchClause(node) {
        report("CatchClause.param", node.param, node);
      },
    };
  },
};

const plugin: Plugin = {
  meta: {
    name: "optional-undefined",
  },
  rules: {
    check: rule,
  },
};

export default plugin;
