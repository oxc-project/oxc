// The entry point and TSDown use the same index to select and compile each printer.
export const TS_FLAG = 1;
export const MAPS_FLAG = 2;
export const COMMENTS_FLAG = 4;

export const PRINTER_PATHS = [
  "./print_js.js",
  "./print_ts.js",
  "./print_js_maps.js",
  "./print_ts_maps.js",
  "./print_js_comments.js",
  "./print_ts_comments.js",
  "./print_js_maps_comments.js",
  "./print_ts_maps_comments.js",
];
