function containsUnknownKeyword(node) {
  if (!node || typeof node !== "object") {
    return false;
  }
  if (node.type === "TSUnknownKeyword") {
    return true;
  }
  for (const key of Object.keys(node)) {
    if (key === "parent") {
      continue;
    }
    const value = node[key];
    if (Array.isArray(value)) {
      for (const item of value) {
        if (containsUnknownKeyword(item)) {
          return true;
        }
      }
    } else if (value && typeof value === "object" && typeof value.type === "string") {
      if (containsUnknownKeyword(value)) {
        return true;
      }
    }
  }
  return false;
}

function checkFunctionBoundaries(context, node) {
  if (node.returnType && containsUnknownKeyword(node.returnType)) {
    context.report({
      node: node.returnType,
      message: "Function return type must not use 'unknown'; define an explicit domain type.",
    });
  }
  if (Array.isArray(node.params)) {
    for (const param of node.params) {
      const annotation =
        param.type === "AssignmentPattern" ? param.left?.typeAnnotation : param.typeAnnotation;
      if (annotation && containsUnknownKeyword(annotation)) {
        context.report({
          node: annotation,
          message: "Function parameter type must not use 'unknown'; define an explicit domain type.",
        });
      }
    }
  }
}

export default {
  meta: {
    name: "mki",
  },
  rules: {
    "no-double-assertion": {
      meta: {
        type: "problem",
        docs: {
          description: "Disallow chained 'as unknown as' and casts to 'unknown'.",
        },
        schema: [],
      },
      create(context) {
        return {
          TSAsExpression(node) {
            if (node.typeAnnotation?.type === "TSUnknownKeyword") {
              context.report({
                node,
                message: "Type assertion to 'unknown' (including 'as unknown as') is forbidden.",
              });
              return;
            }
            if (
              node.expression?.type === "TSAsExpression" &&
              node.expression.typeAnnotation?.type === "TSUnknownKeyword"
            ) {
              context.report({
                node,
                message: "Chained 'as unknown as' type assertion is forbidden.",
              });
            }
          },
          TSTypeAssertion(node) {
            if (node.typeAnnotation?.type === "TSUnknownKeyword") {
              context.report({
                node,
                message: "Angle-bracket assertion to 'unknown' is forbidden.",
              });
            }
          },
        };
      },
    },

    "no-unknown-boundaries": {
      meta: {
        type: "problem",
        docs: {
          description: "Disallow 'unknown' in function parameter and return type annotations.",
        },
        schema: [],
      },
      create(context) {
        return {
          FunctionDeclaration(node) {
            checkFunctionBoundaries(context, node);
          },
          FunctionExpression(node) {
            checkFunctionBoundaries(context, node);
          },
          ArrowFunctionExpression(node) {
            checkFunctionBoundaries(context, node);
          },
          TSFunctionType(node) {
            checkFunctionBoundaries(context, node);
          },
          TSMethodSignature(node) {
            checkFunctionBoundaries(context, node);
          },
        };
      },
    },

    "no-routine-comments": {
      meta: {
        type: "problem",
        docs: {
          description: "Disallow routine comments; allow only '// SAFETY:' or '// INVARIANT:'.",
        },
        schema: [],
      },
      create(context) {
        return {
          Program() {
            const sourceCode = context.sourceCode ?? context.getSourceCode();
            const comments = sourceCode.getAllComments();
            for (const comment of comments) {
              const trimmed = comment.value.trim();
              const isAllowed =
                trimmed.startsWith("SAFETY:") || trimmed.startsWith("INVARIANT:");
              if (!isAllowed) {
                context.report({
                  loc: comment.loc,
                  message:
                    "Routine comments are forbidden. Only '// SAFETY:' or '// INVARIANT:' comments are permitted.",
                });
              }
            }
          },
        };
      },
    },
  },
};
