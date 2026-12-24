// Discriminants of CommentPlacement and CommentContent in oxc_ast.
const PLACEMENTS = ["leading", "trailing", "dangling"];
const PURE = 4,
  NO_SIDE_EFFECTS = 6,
  COVERAGE_IGNORE_FILE = 12;

/**
 * Replace temporary Rust node IDs with their comment groups. Both transfer paths
 * supply four integers per source comment, excluding the synthetic hashbang.
 * @param {object} program
 * @param {object[]} comments
 * @param {number[]} metadata
 * @param {boolean} range
 */
export function attachComments(program, comments, metadata, range) {
  // Only index IDs that own comments. Some ESTree nodes carry two IDs until
  // this point because a Rust wrapper and its child serialize as a single node.
  const owners = new Map();
  for (let i = 0; i < metadata.length; i += 4) owners.set(metadata[i], null);
  const dangling = new Set();
  const stack = [program];
  while (stack.length !== 0) {
    const node = stack.pop();
    const id = node.comment;
    node.comment = null;
    if (Array.isArray(id)) {
      const [primary, wrapper] = id;
      if (owners.has(primary)) owners.set(primary, node);
      if (owners.has(wrapper)) {
        owners.set(wrapper, node);
        // Parameter lists and with clauses lose their delimiters. Individual
        // parameters and catch bindings retain their original placement.
        if (node.params || node.attributes) dangling.add(wrapper);
      }
    } else if (owners.get(id) === null) {
      // A shorthand can serialize one ID twice. Only the first occurrence owns it.
      owners.set(id, node);
    }
    for (const key of Object.keys(node)) {
      if (key === "parent" || key === "comment") continue;
      const child = node[key];
      if (Array.isArray(child)) {
        for (let i = 0; i < child.length; i++) {
          const item = child[i];
          if (item?.type) stack.push(item);
          else if (typeof item === "number" && key === "elements") {
            // Elisions become null in ESTree.
            child[i] = null;
            if (owners.has(item)) {
              owners.set(item, node);
              dangling.add(item);
            }
          }
        }
      } else if (child?.type) stack.push(child);
    }
  }

  // Attach in source order, including when several IDs resolve to the same node.
  const offset = comments.length - metadata.length / 4;
  for (let i = 0; i < metadata.length; i += 4) {
    const id = metadata[i];
    const content = metadata[i + 3];
    const owner = owners.get(id);
    const node = content === COVERAGE_IGNORE_FILE ? program : (owner ?? program);
    const slot =
      content === COVERAGE_IGNORE_FILE
        ? "leading"
        : !owner || dangling.has(id)
          ? "dangling"
          : content === PURE || content === NO_SIDE_EFFECTS
            ? "annotation"
            : PLACEMENTS[metadata[i + 1]];
    const group = (node.comment ??= { leading: [], trailing: [], dangling: [], annotation: [] });
    const { type, value, start, end } = comments[offset + i / 4];
    const newlines = metadata[i + 2];
    const comment = {
      type,
      value,
      start,
      end,
      precededByNewline: (newlines & 1) !== 0,
      followedByNewline: (newlines & 2) !== 0,
    };
    if (range) comment.range = [start, end];
    group[slot].push(comment);
  }
}
