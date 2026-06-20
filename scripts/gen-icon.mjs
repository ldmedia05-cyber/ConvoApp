// Generates app-icon.png (1024x1024) for `tauri icon`.
// Pure Node (no native deps): builds a PNG by hand.
import { deflateSync } from "node:zlib";
import { writeFileSync } from "node:fs";

const SIZE = 1024;

function lerp(a, b, t) {
  return Math.round(a + (b - a) * t);
}

// Brand gradient (indigo) top -> bottom.
const top = [99, 102, 241]; // #6366f1
const bottom = [67, 56, 202]; // #4338ca

const data = Buffer.alloc(SIZE * SIZE * 4);

function setPx(x, y, r, g, b, a) {
  const i = (y * SIZE + x) * 4;
  data[i] = r;
  data[i + 1] = g;
  data[i + 2] = b;
  data[i + 3] = a;
}

const cx = SIZE / 2;
const cy = SIZE / 2;
const radius = SIZE * 0.46; // rounded-square corner radius region

for (let y = 0; y < SIZE; y++) {
  const t = y / (SIZE - 1);
  const bg = [lerp(top[0], bottom[0], t), lerp(top[1], bottom[1], t), lerp(top[2], bottom[2], t)];
  for (let x = 0; x < SIZE; x++) {
    // Rounded square mask (superellipse).
    const nx = (x - cx) / radius;
    const ny = (y - cy) / radius;
    const inside = Math.pow(Math.abs(nx), 4) + Math.pow(Math.abs(ny), 4) <= 1;

    if (!inside) {
      setPx(x, y, 0, 0, 0, 0); // transparent outside
      continue;
    }

    // Four-point sparkle (astroid) in white.
    const sx = (x - cx) / (SIZE * 0.34);
    const sy = (y - cy) / (SIZE * 0.34);
    const star = Math.sqrt(Math.abs(sx)) + Math.sqrt(Math.abs(sy));
    if (star <= 1) {
      setPx(x, y, 255, 255, 255, 255);
    } else {
      setPx(x, y, bg[0], bg[1], bg[2], 255);
    }
  }
}

// Build PNG.
function chunk(type, payload) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(payload.length, 0);
  const typeBuf = Buffer.from(type, "ascii");
  const crc = crc32(Buffer.concat([typeBuf, payload]));
  const crcBuf = Buffer.alloc(4);
  crcBuf.writeUInt32BE(crc >>> 0, 0);
  return Buffer.concat([len, typeBuf, payload, crcBuf]);
}

const crcTable = (() => {
  const table = new Int32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c;
  }
  return table;
})();

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) c = crcTable[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  return c ^ 0xffffffff;
}

const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
const ihdr = Buffer.alloc(13);
ihdr.writeUInt32BE(SIZE, 0);
ihdr.writeUInt32BE(SIZE, 4);
ihdr[8] = 8; // bit depth
ihdr[9] = 6; // color type RGBA
ihdr[10] = 0;
ihdr[11] = 0;
ihdr[12] = 0;

// Add filter byte (0) per scanline.
const raw = Buffer.alloc(SIZE * (SIZE * 4 + 1));
for (let y = 0; y < SIZE; y++) {
  raw[y * (SIZE * 4 + 1)] = 0;
  data.copy(raw, y * (SIZE * 4 + 1) + 1, y * SIZE * 4, (y + 1) * SIZE * 4);
}
const idat = deflateSync(raw, { level: 9 });

const png = Buffer.concat([
  sig,
  chunk("IHDR", ihdr),
  chunk("IDAT", idat),
  chunk("IEND", Buffer.alloc(0)),
]);

writeFileSync(new URL("../app-icon.png", import.meta.url), png);
console.log("wrote app-icon.png", png.length, "bytes");
