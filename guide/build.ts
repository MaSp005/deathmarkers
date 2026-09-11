import fs from "fs";
import MarkdownIt from "markdown-it";
import { frontmatterPlugin } from "@mdit-vue/plugin-frontmatter";
import anchorPlugin from "markdown-it-anchor";

const md = MarkdownIt({ html: true, breaks: true })
  .use(frontmatterPlugin)
  .use(anchorPlugin);

const outline = fs.readFileSync("./outline.html", "utf8");
fs.readdirSync("./pages").forEach(fn => {
  const html = renderGuide(fn);
  fs.writeFileSync(`./build/${fn.replace("md", "html")}`, html, "utf8");
});

function renderGuide(fn: string) {
  console.log(`Rendering guide ${fn}...`);
  let markdown = fs.readFileSync(`./pages/${fn}`, "utf8");
  markdown = markdown.replace(/<!--.*?-->\n?/gs, ""); // Remove comments
  let chapters = markdown.split("\n")
    .filter(x => x.startsWith("##"))
    .map(x => x.slice(2).trimEnd().replace(" ", "")); // Identify headings

  // Index Chapters by heading depth and render nested <ol>s
  let levels = [0];
  let last = 0;
  chapters = chapters.map((x, i) => {
    let c = x.search(/[^#]/);
    x = x.slice(c);
    if (c > last) levels[c] = 0;
    if (c < last) levels.splice(c + 1, Infinity);
    if (!levels[c]) levels[c] = 0;
    last = c;
    return `${"\t".repeat(c)}${++levels[c]}. [${x}]` +
      `(#${x.toLowerCase().replaceAll(" ", "-")})`;
  });
  markdown = markdown.replace("?TOC",
    chapters.join("\n"));

  let env: { frontmatter?: Record<string, any> } = {};
  let html = md.render(markdown, env);
  html = outline.replace("~~~", html);
  html = html.replace("?TITLE", env.frontmatter!.title ?? "DeathMarkers Creator Guide");
  html = html.replace("?DESC", env.frontmatter!.description ?? "");
  // markdown preview requires directory, running server hosts files on root
  html = html.replace(/src=".*?front\//g, "src=\"");
  // Replace newlines and whitespace between HTML tags
  html = html.replace(/>\s+</g, "><");
  html = html.replace(/(?<=\n)\s*(?=\S)/g, "");
  return html;
}
