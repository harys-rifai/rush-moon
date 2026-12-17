import { copyFileSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

// Re-applies the Moonlight branding to the generated admin index.html and
// copies the theme stylesheet into dist after every vite build.
const root = dirname(fileURLToPath(import.meta.url));
const dist = join(root, "dist");
const index = join(dist, "index.html");

const themeVersion = "2";
const stockFavicons = `    <link rel="apple-touch-icon" sizes="180x180" href="./images/favicon/apple-touch-icon.png">
    <link rel="mask-icon" href="./images/favicon/safari-pinned-tab.svg" color="#000000">
    <link rel="shortcut icon" type="image/png" href="./images/favicon/favicon.png">`;
const brandedHead = `    <link rel="icon" type="image/svg+xml" href="/static/icon.svg?v=2">
    <link rel="apple-touch-icon" sizes="180x180" href="/static/icon.png?v=2">
    <link rel="mask-icon" href="./images/favicon/safari-pinned-tab.svg" color="#000000">

    <link rel="preload" href="/static/InterVariable.woff2?v=4.0" as="font" type="font/woff2" crossorigin>
    <link rel="stylesheet" href="./moonlight-admin.css?v=${themeVersion}">`;

let html = readFileSync(index, "utf8");
if (html.includes(stockFavicons)) html = html.replace(stockFavicons, brandedHead);
// Keep the cache-busting version in sync even when the head is already branded.
html = html.replace(/\.\/moonlight-admin\.css\?v=\d+/, `./moonlight-admin.css?v=${themeVersion}`);
if (!html.includes("moonlight-admin.css")) {
    throw new Error("admin index branding patch failed: expected favicon block not found");
}
writeFileSync(index, html);
copyFileSync(join(root, "moonlight-admin.css"), join(dist, "moonlight-admin.css"));
