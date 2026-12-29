// Compile-time flag injected by Vite (`--mode pages`). Static preview builds
// run on GitHub Pages without the wasmline-ui server and serve demo data.
export const IS_PREVIEW = typeof __PREVIEW__ !== 'undefined' && __PREVIEW__
