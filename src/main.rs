//! Builds potion-lang.org into `dist/`: the front page, and the documentation
//! from the repositories cloned next to this one. See README.md.

mod docs;
mod highlight;
mod site;

use docs::Page;
use highlight::{escape, highlight};
use site::Site;
use std::fs;
use std::path::Path;

fn main() {
    if std::env::args().skip(1).ne(["build".to_string()]) {
        eprintln!("usage: cargo run -- build");
        std::process::exit(2);
    }
    if let Err(why) = build() {
        eprintln!("error: {why}");
        std::process::exit(1);
    }
}

fn build() -> Result<(), String> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = here.join("dist");
    let site: Site = toml::from_str(&read(&here.join("site.toml"))?).map_err(|e| format!("site.toml: {e}"))?;
    let (pages, warnings) = docs::pages(&site, &here.join(".."))?;
    // GitHub shows a line that starts so on the page of the workflow's run.
    let mark = if std::env::var_os("GITHUB_ACTIONS").is_some() { "::warning::" } else { "warning: " };
    warnings.iter().for_each(|w| println!("{mark}{w}"));

    if out.exists() {
        fs::remove_dir_all(&out).map_err(|e| format!("cannot empty {}: {e}", out.display()))?;
    }
    for file in fs::read_dir(here.join("static")).map_err(|e| e.to_string())? {
        let file = file.map_err(|e| e.to_string())?;
        write(&out.join(file.file_name()), &fs::read(file.path()).map_err(|e| e.to_string())?)?;
    }

    let templates = Templates { site: &site, folder: here.join("templates") };
    let home = templates.fill_home(here)?;
    let title = "Potion: a typed language for the BEAM";
    let about = "Potion is a statically typed language for the Erlang virtual machine. Its pure functions compile to Rust.";
    write(&out.join("index.html"), templates.page("", "", title, about, "home", &home)?.as_bytes())?;
    let missing = "<main class=\"plain\"><h1>There is no page here</h1><p>Its address may have changed. The <a href=\"/docs/\">documentation</a> lists every page, and its search finds the rest.</p></main>";
    // (It is shown at any address, so its links start at the root.)
    write(&out.join("404.html"), templates.page("/", "404.html", "Not found - Potion", about, "", missing)?.as_bytes())?;

    write(&out.join("docs/index.html"), templates.page("../", "docs/", "Documentation - Potion", "All pages of Potion's documentation: the language, its tools and packages.", "docs", &contents(&site, &pages))?.as_bytes())?;
    for (i, page) in pages.iter().enumerate() {
        let body = documentation(&site, &pages, i);
        let html = templates.page("../../", &format!("docs/{}/", page.slug), &format!("{} - Potion", page.plain_title), &page.description, "docs", &body)?;
        write(&out.join("docs").join(&page.slug).join("index.html"), html.as_bytes())?;
    }

    let mut found = Vec::new();
    for page in &pages {
        for (anchor, heading, text) in &page.parts {
            let address = if anchor.is_empty() { format!("{}/", page.slug) } else { format!("{}/#{anchor}", page.slug) };
            found.push([&page.plain_title, heading, &address, text].map(String::from));
        }
    }
    write(&out.join("search.json"), &serde_json::to_vec(&found).unwrap())?;

    let addresses = ["".to_string(), "docs/".to_string()].into_iter().chain(pages.iter().map(|p| format!("docs/{}/", p.slug)));
    let map: String = addresses.map(|a| format!("<url><loc>{}/{a}</loc></url>\n", site.address)).collect();
    write(&out.join("sitemap.xml"), format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{map}</urlset>\n").as_bytes())?;
    write(&out.join("robots.txt"), format!("User-agent: *\nAllow: /\nSitemap: {}/sitemap.xml\n", site.address).as_bytes())?;
    println!("{} pages in {}", pages.len() + 3, out.display());
    Ok(())
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::create_dir_all(path.parent().unwrap()).and_then(|()| fs::write(path, bytes)).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

struct Templates<'a> {
    site: &'a Site,
    folder: std::path::PathBuf,
}

impl Templates<'_> {
    /// A whole page around `body`. `root` leads from the page to the site's
    /// start; `at` is the page's own address, from there.
    fn page(&self, root: &str, at: &str, title: &str, description: &str, kind: &str, body: &str) -> Result<String, String> {
        fill(&read(&self.folder.join("page.html"))?, |name| {
            Ok(match name {
                "root" => root.to_string(),
                "url" => format!("{}/{at}", self.site.address),
                "address" => self.site.address.clone(),
                "title" => escape(title),
                "description" => escape(description),
                "kind" => kind.to_string(),
                "github" => self.site.github.clone(),
                "tour" => self.site.tour.clone(),
                "body" => body.to_string(),
                _ => return Err(format!("page.html: there is no {{{{{name}}}}}")),
            })
        })
    }

    /// The front page. `{{code <file>}}` is a file of samples/, coloured, and
    /// `{{output <file>}}` what the compiler or the program says to it.
    fn fill_home(&self, here: &Path) -> Result<String, String> {
        fill(&read(&self.folder.join("home.html"))?, |name| {
            Ok(match name.split_once(' ') {
                Some(("code", file)) => highlight(file.rsplit('.').next().unwrap(), read(&here.join("samples").join(file))?.trim_end()),
                Some(("output", file)) => escape(read(&here.join("samples").join(file))?.trim_end()),
                _ if name == "bottle" => read(&self.folder.join("bottle.svg"))?,
                _ if name == "github" => self.site.github.clone(),
                _ if name == "tour" => self.site.tour.clone(),
                _ => return Err(format!("home.html: there is no {{{{{name}}}}}")),
            })
        })
    }
}

/// Puts a value in the place of each `{{name}}`.
fn fill(template: &str, value: impl Fn(&str) -> Result<String, String>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = template;
    while let Some((before, after)) = rest.split_once("{{") {
        let (name, after) = after.split_once("}}").ok_or("a template has `{{` without `}}`")?;
        out += before;
        out += &value(name)?;
        rest = after;
    }
    Ok(out + rest)
}

/// The page with all pages, `/docs/`.
fn contents(site: &Site, pages: &[Page]) -> String {
    let mut out = String::from("<main class=\"contents\"><h1>Documentation</h1><div class=\"groups\">");
    for (i, group) in site.groups.iter().enumerate() {
        out += &format!("<section><h2>{}</h2><ul>", escape(&group.title));
        for page in pages.iter().filter(|p| p.group == i) {
            out += &format!("<li><a href=\"{}/\">{}</a></li>", page.slug, page.title);
        }
        out += "</ul></section>";
    }
    out + "</div></main>"
}

/// The body of a page of the documentation: the menu, the text, and the
/// list of its headings.
fn documentation(site: &Site, pages: &[Page], at: usize) -> String {
    let page = &pages[at];
    let mut out = String::from("<div class=\"docs\"><nav class=\"menu\" id=\"menu\" aria-label=\"Documentation\">");
    for (i, group) in site.groups.iter().enumerate() {
        out += &format!("<h2>{}</h2><ul>", escape(&group.title));
        for (j, p) in pages.iter().enumerate().filter(|(_, p)| p.group == i) {
            let now = if j == at { " aria-current=\"page\"" } else { "" };
            out += &format!("<li><a href=\"../{}/\"{now}>{}</a></li>", p.slug, p.title);
        }
        out += "</ul>";
    }
    out += &format!("</nav><main><article><h1>{}</h1>\n{}</article><footer class=\"around\">", page.title, page.body);
    if let Some(before) = at.checked_sub(1).map(|i| &pages[i]) {
        out += &format!("<a class=\"before\" rel=\"prev\" href=\"../{}/\"><small>Previous</small>{}</a>", before.slug, before.title);
    }
    if let Some(next) = pages.get(at + 1) {
        out += &format!("<a class=\"next\" rel=\"next\" href=\"../{}/\"><small>Next</small>{}</a>", next.slug, next.title);
    }
    out += &format!("<p><a href=\"{}\">This page on GitHub</a></p></footer></main>", page.source);
    if page.headings.len() > 1 {
        out += "<nav class=\"headings\" aria-label=\"On this page\"><h2>On this page</h2><ul>";
        for (level, anchor, title) in &page.headings {
            out += &format!("<li class=\"level-{level}\"><a href=\"#{}\">{title}</a></li>", escape(anchor));
        }
        out += "</ul></nav>";
    }
    out + "</div>"
}
