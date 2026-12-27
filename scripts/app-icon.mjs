import fs from 'node:fs'
import { Resvg } from '@resvg/resvg-js'

const source = fs.readFileSync('src-tauri/icons/app.svg', 'utf8')
function render(width) {
  return new Resvg(source, {
    font: { loadSystemFonts: false },
    fitTo: { mode: 'width', value: width }
  }).render().asPng()
}

fs.writeFileSync('src-tauri/icons/icon.png', render(1024))
fs.writeFileSync('public/app.png', render(256))

// Render the Windows frames independently so the smallest ones stay sharp.
const sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
const header = Buffer.alloc(6 + sizes.length * 16)
header.writeUInt16LE(1, 2)
header.writeUInt16LE(sizes.length, 4)
let offset = header.length
const frames = sizes.map((size, index) => {
  const png = render(size)
  const entry = 6 + index * 16
  header[entry] = header[entry + 1] = size % 256
  header.writeUInt16LE(1, entry + 4)
  header.writeUInt16LE(32, entry + 6)
  header.writeUInt32LE(png.length, entry + 8)
  header.writeUInt32LE(offset, entry + 12)
  offset += png.length
  return png
})
fs.writeFileSync('src-tauri/icons/icon.ico', Buffer.concat([header, ...frames]))
