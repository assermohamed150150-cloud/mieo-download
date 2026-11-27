// Build the UI: TypeScript -> bundled JS, copy assets to src-ui/dist.
// Uses esbuild when available; falls back to a plain copy of prebuilt dist.
import { existsSync, mkdirSync, copyFileSync } from "node:fs";
import { execSync } from "node:child_process";
const out = "src-ui/dist";
mkdirSync(out, { recursive: true });
try {
  execSync(`npx esbuild src-ui/src/app.ts --bundle --format=esm --outfile=${out}/app.js`, { stdio: "inherit" });
} catch {
  if (!existsSync(`${out}/app.js`)) throw new Error("esbuild failed and no prebuilt dist found");
  console.log("using prebuilt dist");
}
copyFileSync("src-ui/index.html", `${out}/index.html`);
copyFileSync("src-ui/src/styles.css", `${out}/styles.css`);
console.log("UI built ->", out);
