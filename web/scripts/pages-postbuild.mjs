// GitHub Pages has no SPA rewrite rules: serve the app shell for unknown paths
// via 404.html so deep links such as /wasmline-ui/builds/<id> resolve.
import { copyFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const webRoot = dirname(dirname(fileURLToPath(import.meta.url)))
const dist = join(webRoot, 'dist')
copyFileSync(join(dist, 'index.html'), join(dist, '404.html'))
writeFileSync(join(dist, '.nojekyll'), '')
