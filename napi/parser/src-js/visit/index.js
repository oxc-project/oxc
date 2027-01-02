import { createRequire } from "node:module";

// Lazy-loaded when first construct a `Visitor`
let walkProgram = null,
  addVisitorToCompiled,
  createCompiledVisitor,
  finalizeCompiledVisitor,
  resetCompiledVisitorState;

/**
 * Visitor class for traversing AST.
 */
export class Visitor {
  #compiledVisitor = null;

  constructor(visitor) {
    if (walkProgram === null) {
      const require = createRequire(import.meta.url);
      ({
        addVisitorToCompiled,
        createCompiledVisitor,
        finalizeCompiledVisitor,
        resetCompiledVisitorState,
      } = require("./visitor.js"));
      ({ walkProgram } = require("../generated/visit/walk.js"));
    }

    const compiledVisitor = createCompiledVisitor();
    try {
      addVisitorToCompiled(visitor);
      if (finalizeCompiledVisitor()) this.#compiledVisitor = compiledVisitor;
    } finally {
      resetCompiledVisitorState();
    }
  }

  /**
   * Visit AST.
   * @param program - The AST to visit.
   * @returns {undefined}
   */
  visit(program) {
    const compiledVisitor = this.#compiledVisitor;
    if (compiledVisitor !== null) walkProgram(program, compiledVisitor);
  }
}
