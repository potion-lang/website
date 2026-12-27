//! The documentation: Markdown files of the other repositories, cut into
//! pages, with their links turned into links between those pages.

use crate::highlight::{escape, highlight};
use crate::site::{Entry, Site};
use pulldown_cmark::{html, CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::HashMap;
use std::path::Path;

type Events = Vec<Event<'static>>;

/// A file cut at its `##` headings. The first section is what stands above
/// them, under the file's `#` heading.
struct Section {
    /// The heading as the file writes it, with its backticks.
    heading: String,
    anchor: String,
    line: usize,
    events: Events,
    /// The anchors of all headings, in order, the section's own one first.
    anchors: Vec<String>,
}

pub struct Page {
    pub group: usize,
    pub slug: String,
    /// The title as HTML (`<code>` for backticks), and as plain text.
    pub title: String,
    pub plain_title: String,
    pub description: String,
    pub body: String,
    /// The headings below the title: level (2 or 3), anchor, HTML.
    pub headings: Vec<(u8, String, String)>,
    /// Where the page is written, on GitHub.
    pub source: String,
    /// For the search: anchor, heading and text of each part.
    pub parts: Vec<(String, String, String)>,
}

/// A page before its links are known.
struct Plan {
    group: usize,
    file: String,
    slug: String,
    title: Option<String>,
    sections: Vec<Section>,
    /// Cut out of a file: its `##` heading is the title.
    split: bool,
    /// All of the file, or the start of a file that is split.
    stands_for_file: bool,
}

/// Where a heading of a file ended up: the page, and whether it is the title.
struct Target {
    slug: String,
    is_title: bool,
}

#[derive(Default)]
struct Targets {
    files: HashMap<String, String>,
    headings: HashMap<(String, String), Target>,
}

/// The pages, in the order of the menu, and what is wrong with the files.
pub fn pages(site: &Site, repositories: &Path) -> Result<(Vec<Page>, Vec<String>), String> {
    let mut warnings = Vec::new();
    let mut plans: Vec<Plan> = Vec::new();
    let mut split: HashMap<String, Vec<Option<Section>>> = HashMap::new();
    let read = |file: &str| {
        let path = repositories.join(file);
        std::fs::read_to_string(&path).map(|text| sections(&text)).map_err(|e| format!("cannot read {}: {e}", path.display()))
    };

    for (group, g) in site.groups.iter().enumerate() {
        if let (Some(file), Some(intro)) = (&g.split, &g.intro) {
            let mut all: Vec<_> = read(file)?.into_iter().map(Some).collect();
            let first = all[0].take().unwrap();
            split.insert(file.clone(), all);
            plans.push(Plan { group, file: file.clone(), slug: intro.slug.clone(), title: Some(intro.title.clone()), sections: vec![first], split: false, stands_for_file: true });
        }
        for entry in &g.pages {
            match entry {
                Entry::Section(heading) => {
                    let file = g.split.as_ref().ok_or(format!("the group {:?} lists the section {heading:?}, but has no `split`", g.title))?;
                    let all = split.get_mut(file).ok_or(format!("no group before {:?} has an `intro` for {file}", g.title))?;
                    match all.iter_mut().find(|s| s.as_ref().is_some_and(|s| s.heading == *heading)) {
                        Some(found) => plans.push(cut(group, file, found.take().unwrap())),
                        None => warnings.push(format!("{file} has no section {heading:?}, which site.toml lists")),
                    }
                }
                Entry::File { file, sections: wanted, title, slug } => {
                    let mut all = read(file)?;
                    if let Some(wanted) = wanted {
                        for w in wanted.iter().filter(|w| all.iter().all(|s| s.heading != **w)) {
                            warnings.push(format!("{file} has no section {w:?}, which site.toml lists"));
                        }
                        all.retain(|s| wanted.contains(&s.heading));
                    }
                    let name = Path::new(file).file_stem().unwrap().to_str().unwrap();
                    plans.push(Plan {
                        group,
                        file: file.clone(),
                        slug: slug.clone().unwrap_or_else(|| name.to_string()),
                        title: title.clone(),
                        sections: all,
                        split: false,
                        stands_for_file: wanted.is_none(),
                    });
                }
            }
        }
    }
    // Sections that are new in a file get their page without a change here.
    for (file, left) in split {
        for section in left.into_iter().flatten() {
            let group = site.groups.iter().position(|g| g.rest).ok_or("no group has `rest = true`")?;
            warnings.push(format!("site.toml does not list {:?} of {file}: it goes to the end of {:?}", section.heading, site.groups[group].title));
            plans.push(cut(group, &file, section));
        }
    }
    plans.sort_by_key(|p| p.group);

    let mut targets = Targets::default();
    let mut slugs = HashMap::new();
    for p in &plans {
        if let Some(other) = slugs.insert(&p.slug, &p.file) {
            return Err(format!("two pages have the address docs/{}/: of {other} and of {}", p.slug, p.file));
        }
        if p.stands_for_file {
            targets.files.insert(p.file.clone(), p.slug.clone());
        }
        for (i, s) in p.sections.iter().enumerate() {
            for (j, anchor) in s.anchors.iter().enumerate() {
                let is_title = i == 0 && j == 0 && p.sections[0].is_titled(p.split);
                targets.headings.insert((p.file.clone(), anchor.clone()), Target { slug: p.slug.clone(), is_title });
            }
        }
    }
    let pages = plans.into_iter().map(|p| render(p, &targets, site, repositories, &mut warnings)).collect();
    Ok((pages, warnings))
}

impl Section {
    /// Is the section's own heading the title of the page that starts with it?
    fn is_titled(&self, split: bool) -> bool {
        split || matches!(self.events.first(), Some(Event::Start(Tag::Heading { level: HeadingLevel::H1, .. })))
    }
}

fn cut(group: usize, file: &str, section: Section) -> Plan {
    let slug = section.anchor.split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-");
    Plan { group, file: file.to_string(), slug, title: None, sections: vec![section], split: true, stands_for_file: false }
}

fn sections(text: &str) -> Vec<Section> {
    let mut all = Vec::new();
    let mut now = Section { heading: String::new(), anchor: String::new(), line: 1, events: Vec::new(), anchors: Vec::new() };
    let mut used: HashMap<String, usize> = HashMap::new();
    let events: Vec<_> = Parser::new_ext(text, Options::ENABLE_TABLES).into_offset_iter().collect();
    for (i, (event, range)) in events.iter().enumerate() {
        if let Event::Start(Tag::Heading { level, .. }) = event {
            let title: Events = events[i + 1..].iter().map(|(e, _)| e.clone().into_static()).take_while(|e| !matches!(e, Event::End(TagEnd::Heading(_)))).collect();
            let anchor = unique(anchor(&plain(&title)), &mut used);
            if *level <= HeadingLevel::H2 && i > 0 {
                all.push(std::mem::replace(&mut now, Section { heading: String::new(), anchor: String::new(), line: 0, events: Vec::new(), anchors: Vec::new() }));
            }
            if now.anchors.is_empty() {
                now.heading = text[range.clone()].trim().trim_start_matches('#').trim().to_string();
                now.anchor = anchor.clone();
                now.line = text[..range.start].matches('\n').count() + 1;
            }
            now.anchors.push(anchor);
        }
        now.events.push(event.clone().into_static());
    }
    all.push(now);
    all
}

/// A heading's anchor, as GitHub makes it: the files link to these.
fn anchor(title: &str) -> String {
    title.to_lowercase().chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_')).map(|c| if c == ' ' { '-' } else { c }).collect()
}

fn unique(anchor: String, used: &mut HashMap<String, usize>) -> String {
    let times = used.entry(anchor.clone()).or_insert(0);
    *times += 1;
    if *times == 1 { anchor } else { format!("{anchor}-{}", *times - 1) }
}

fn plain(events: &[Event]) -> String {
    let mut text = String::new();
    for e in events {
        match e {
            Event::Text(t) | Event::Code(t) => text += t,
            Event::SoftBreak | Event::HardBreak | Event::End(_) => text.push(' '),
            _ => {}
        }
    }
    text.trim_end().to_string()
}

fn to_html(events: &[Event<'static>]) -> String {
    let mut out = String::new();
    html::push_html(&mut out, events.iter().cloned());
    out
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The start of a text, for search results of other sites.
fn shortened(text: &str) -> String {
    let text = one_line(text);
    if text.chars().count() <= 160 {
        return text.trim_end_matches(':').to_string();
    }
    let start: String = text.chars().take(157).collect();
    format!("{}...", start.rsplit_once(' ').map_or(&*start, |(whole, _)| whole))
}

fn render(plan: Plan, targets: &Targets, site: &Site, repositories: &Path, warnings: &mut Vec<String>) -> Page {
    let mut page = Page {
        group: plan.group,
        slug: plan.slug.clone(),
        title: plan.title.as_deref().map(escape).unwrap_or_default(),
        plain_title: plan.title.clone().unwrap_or_default(),
        description: String::new(),
        body: String::new(),
        headings: Vec::new(),
        source: format!("{}#L{}", on_github(site, &plan.file, repositories), plan.sections.first().map_or(1, |s| s.line)),
        parts: vec![(String::new(), String::new(), String::new())],
    };
    let titled = plan.sections.first().is_some_and(|s| s.is_titled(plan.split));
    let mut out: Events = Vec::new();
    // Where the paragraph starts in its part's text.
    let mut paragraph = 0;
    for (i, section) in plan.sections.into_iter().enumerate() {
        let mut anchors = section.anchors.into_iter();
        let mut events = section.events.into_iter();
        while let Some(event) = events.next() {
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    let title: Events = events.by_ref().take_while(|e| !matches!(e, Event::End(TagEnd::Heading(_)))).collect();
                    let anchor = anchors.next().unwrap();
                    let (html, text) = (to_html(&title), plain(&title));
                    if i == 0 && titled && page.headings.is_empty() && page.parts.len() == 1 && page.parts[0].2.is_empty() {
                        if plan.title.is_none() {
                            (page.title, page.plain_title) = (html, text);
                        }
                        continue;
                    }
                    let level = level as u8 - u8::from(plan.split);
                    out.push(Event::Html(
                        format!("<h{level} id=\"{0}\">{html} <a class=\"anchor\" href=\"#{0}\" aria-label=\"Link to this section\">#</a></h{level}>\n", escape(&anchor)).into(),
                    ));
                    if level <= 3 {
                        page.headings.push((level, anchor.clone(), html));
                    }
                    page.parts.push((anchor, text, String::new()));
                }
                Event::Start(Tag::CodeBlock(kind)) => {
                    let code: String = events.by_ref().take_while(|e| !matches!(e, Event::End(TagEnd::CodeBlock))).filter_map(|e| if let Event::Text(t) = e { Some(t.to_string()) } else { None }).collect();
                    let name = match &kind {
                        CodeBlockKind::Fenced(name) => name.to_string(),
                        CodeBlockKind::Indented => String::new(),
                    };
                    out.push(Event::Html(code_block(&name, &code).into()));
                    page.parts.last_mut().unwrap().2 += &format!("{code} ");
                }
                Event::Start(Tag::Table(columns)) => {
                    out.push(Event::Html("<div class=\"table\">".into()));
                    out.push(Event::Start(Tag::Table(columns)));
                }
                Event::End(TagEnd::Table) => {
                    out.push(Event::End(TagEnd::Table));
                    out.push(Event::Html("</div>\n".into()));
                }
                Event::Start(Tag::Link { link_type, dest_url, title, id }) => {
                    let dest_url: CowStr = match link(&dest_url, &plan.file, targets, site, repositories) {
                        Ok(url) => url.into(),
                        Err(why) => {
                            warnings.push(why);
                            dest_url
                        }
                    };
                    out.push(Event::Start(Tag::Link { link_type, dest_url, title, id }));
                }
                Event::Start(Tag::Paragraph) => {
                    paragraph = page.parts.last().unwrap().2.len();
                    out.push(event);
                }
                Event::End(TagEnd::Paragraph) => {
                    let text = &mut page.parts.last_mut().unwrap().2;
                    if page.description.is_empty() {
                        page.description = shortened(&text[paragraph..]);
                    }
                    text.push(' ');
                    out.push(event);
                }
                event => {
                    let text = &mut page.parts.last_mut().unwrap().2;
                    match &event {
                        Event::Text(t) | Event::Code(t) => *text += t,
                        Event::SoftBreak | Event::End(TagEnd::TableCell | TagEnd::Item) => text.push(' '),
                        _ => {}
                    }
                    out.push(event);
                }
            }
        }
    }
    page.body = to_html(&out);
    if page.description.is_empty() {
        page.description = format!("{} in Potion, a typed language for the BEAM.", page.plain_title);
    }
    page.parts.iter_mut().for_each(|p| p.2 = one_line(&p.2));
    page
}

pub fn code_block(name: &str, code: &str) -> String {
    // (tabindex: a wide block scrolls, also with the keyboard.)
    format!("<pre tabindex=\"0\"><code>{}</code></pre>\n", highlight(name, code.trim_end()))
}

/// The address on GitHub of a file or folder, given from the repositories' folder.
fn on_github(site: &Site, file: &str, repositories: &Path) -> String {
    let (repository, path) = file.split_once('/').unwrap_or((file, ""));
    if path.is_empty() {
        return format!("{}/{repository}", site.github);
    }
    let kind = if repositories.join(file).is_dir() { "tree" } else { "blob" };
    format!("{}/{repository}/{kind}/main/{path}", site.github)
}

/// Where a link of `from` leads on the website. Links between pages are
/// relative, so that the site works at any address.
fn link(url: &str, from: &str, targets: &Targets, site: &Site, repositories: &Path) -> Result<String, String> {
    let github = format!("{}/", site.github);
    let inside = if let Some((repository, path)) = url.strip_prefix(&github).and_then(|rest| rest.split_once("/blob/main/")) {
        format!("{repository}/{path}")
    } else if url.contains("://") || url.starts_with("mailto:") {
        return Ok(url.to_string());
    } else if url.starts_with('#') {
        format!("{from}{url}")
    } else {
        // From the folder of `from`, with `..` taken away.
        let mut path: Vec<&str> = from.split('/').collect();
        path.pop();
        for part in url.split('/') {
            match part {
                ".." => drop(path.pop()),
                "." | "" => {}
                _ => path.push(part),
            }
        }
        path.join("/")
    };
    let (file, anchor) = inside.split_once('#').map_or((&*inside, None), |(f, a)| (f, Some(a)));
    if let Some(anchor) = anchor {
        match targets.headings.get(&(file.to_string(), anchor.to_string())) {
            Some(t) if t.is_title => return Ok(format!("../{}/", t.slug)),
            Some(t) => return Ok(format!("../{}/#{anchor}", t.slug)),
            None if targets.files.contains_key(file) => return Err(format!("{from} links to {url}, a heading that is not there")),
            None => {}
        }
    } else if let Some(slug) = targets.files.get(file) {
        return Ok(format!("../{slug}/"));
    }
    if !repositories.join(file).exists() {
        return Err(format!("{from} links to {url}, a file that is not there"));
    }
    Ok(on_github(site, file, repositories) + &anchor.map(|a| format!("#{a}")).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_the_anchors_of_github() {
        assert_eq!(anchor("? and let ... else"), "-and-let--else");
        assert_eq!(anchor("Clauses and -> bodies"), "clauses-and---bodies");
        assert_eq!(anchor("The pipe |>"), "the-pipe-");
    }

    #[test]
    fn cuts_a_file_at_its_second_headings() {
        let all = sections("# T\n\nHi.\n\n## `a`: b\n\n### c\n\n```text\n## no heading\n```\n\n## c\n");
        let seen: Vec<_> = all.iter().map(|s| (&*s.heading, s.line, s.anchors.join(" "))).collect();
        assert_eq!(seen, [("T", 1, "t".into()), ("`a`: b", 5, "a-b c".into()), ("c", 13, "c-1".into())]);
    }
}
