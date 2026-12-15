/**
 * HTML fence in @example.
 *
 * @example
 * ```html
 * <div>
 *   <a title="a">text</a>
 * </div>
 * ```
 */
const a = 1;

/**
 * Previously broken 2-space indented HTML fence self-heals.
 *
 * @example
 *   ```html
 *   <div>
 *     <a title="a">text</a>
 *   </div>
 *   ```
 */
const b = 1;

/**
 * JS/TS fence formats inner code with no outer indent.
 *
 * @example
 *   ```ts
 *   const x=1
 *   const y = [1,2,3]
 *   ```
 */
const c = 1;

/**
 * Untagged fence stays verbatim without JS parsing or 4-space conversion.
 *
 * @example
 * ```
 * <a title="a">text</a>
 * ```
 */
const d = 1;

/**
 * Tilde fences (non-JS and TS).
 *
 * @example
 * ~~~html
 * <section>
 *   <p>hello</p>
 * </section>
 * ~~~
 *
 * @example
 * ~~~ts
 * const z=42
 * ~~~
 */
const e = 1;

/**
 * 4-backtick outer fence containing a 3-backtick inner block and text after backticks.
 *
 * @example
 * ````md
 * ```html
 * <a title="a">text</a>
 * ```
 * ``` not a closing fence
 * ````
 */
const f = 1;

/**
 * Prose followed by an indented fence.
 *
 * @example
 * Basic usage:
 *
 *   ```html
 *   <div>
 *     <span>ok</span>
 *   </div>
 *   ```
 */
const g = 1;

/**
 * Caption with fenced code block.
 *
 * @example <caption>HTML snippet</caption>
 *   ```html
 *   <a title="a">text</a>
 *   ```
 */
const h = 1;

/**
 * Empty fenced code block.
 *
 * @example
 * ```js
 * ```
 */
const i = 1;

/**
 * Plain unfenced JS @example keeps upstream-compatible indented formatting.
 *
 * @example
 * const x=1
 */
const j = 1;
