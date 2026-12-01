use std::collections::{BTreeMap, BTreeSet};

#[path = "flows.rs"]
mod flows;
use std::fmt::Write;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::Mutex;

pub(super) enum Status {
    Matched,
    Difference,
    MissingCapture,
}

type ScreenIndex = BTreeMap<String, BTreeMap<(String, String), Status>>;

pub(super) fn record(platform: &str, screen: &str, state: &str, status: Status) -> io::Result<()> {
    static CAPTURES: Mutex<ScreenIndex> = Mutex::new(BTreeMap::new());
    let mut captures = CAPTURES.lock().unwrap();
    captures
        .entry(screen.to_owned())
        .or_default()
        .insert((state.to_owned(), platform.to_owned()), status);

    let mut navigation = String::new();
    let mut rows = String::new();
    let output = Path::new("target/screen-gallery");
    fs::create_dir_all(output)?;
    let mut assigned = BTreeSet::new();
    let change_count = captures
        .values()
        .flat_map(|states| states.values())
        .filter(|status| !matches!(status, Status::Matched))
        .count();
    let total: usize = captures.values().map(BTreeMap::len).sum();
    let mut review = Review {
        list: String::new(),
        number: 0,
        count: change_count,
    };
    for &(section, flows) in flows::SECTIONS {
        let mut flow_list = String::new();
        let mut links = String::new();
        for &(anchor, title, columns) in flows {
            let mut lanes = String::new();
            let mut platform_links = String::new();
            for (platform, label) in [("macos", "Mac"), ("iphone", "iPhone")] {
                let mut cells = String::new();
                let mut populated = false;
                for column in columns {
                    cells.push_str("<div class='step'>");
                    for &(key, caption) in *column {
                        let (screen, state) = key.split_once('/').unwrap();
                        let entry = (state.to_owned(), platform.to_owned());
                        if let Some(outcome) =
                            captures.get(screen).and_then(|states| states.get(&entry))
                        {
                            assigned.insert((screen, state));
                            card(
                                &mut cells,
                                platform,
                                key,
                                caption,
                                outcome,
                                output,
                                &mut review,
                                &format!("{section} / {title} · {label}"),
                            );
                            populated = true;
                        }
                    }
                    cells.push_str("</div>");
                }
                if populated {
                    write!(platform_links, "<a href='#{anchor}-{platform}'>{label}</a>").unwrap();
                    write!(
                        lanes,
                        "<div class='lane' id='{anchor}-{platform}'><h4>{label}</h4>{cells}</div>"
                    )
                    .unwrap();
                }
            }
            if !lanes.is_empty() {
                write!(links, "<a href='#{anchor}'>{title}</a>").unwrap();
                write!(flow_list, "<section id='{anchor}'><header class='flow-title'><h3>{title}</h3><nav aria-label='{title} platforms'>{platform_links}</nav></header><div class='flow' style='--steps:{}'>{lanes}</div></section>", columns.len()).unwrap();
            }
        }

        if !flow_list.is_empty() {
            let id = format!("section-{}", section.to_lowercase());
            write!(
                navigation,
                "<div><h2><a href='#{id}'>{section}</a></h2>{links}</div>"
            )
            .unwrap();
            write!(
                rows,
                "<section class='group' id='{id}'><h2>{section}</h2>{flow_list}</section>"
            )
            .unwrap();
        }
    }

    // A new test appears immediately, even before it has a place in a flow.
    for (screen, states) in captures.iter() {
        for ((state, platform), outcome) in states {
            if !assigned.contains(&(screen.as_str(), state.as_str())) {
                let key = format!("{screen}/{state}");
                write!(rows, "<section><h2>{key}</h2><h3>{platform}</h3>").unwrap();
                card(
                    &mut rows,
                    platform,
                    &key,
                    state,
                    outcome,
                    output,
                    &mut review,
                    &format!("{screen} · {platform}"),
                );
                rows.push_str("</section>");
            }
        }
    }
    let summary = if change_count == 0 {
        let noun = if total == 1 { "capture" } else { "captures" };
        format!("<p class='result'>{total} {noun} matched</p>")
    } else {
        let noun = if change_count == 1 {
            "change"
        } else {
            "changes"
        };
        format!(
            "<section class='results'><h2>{change_count} {noun} <small>of {total} captures</small></h2><ul>{}</ul></section>",
            review.list
        )
    };
    let page = include_str!("gallery.template.html")
        .replace("/* comparison viewer */", include_str!("comparison.js"))
        .replace("<!-- results -->", &summary)
        .replace("<!-- navigation -->", &navigation)
        .replace("<!-- captures -->", &rows);
    fs::write(output.join("index.html"), page)
}

struct Review {
    list: String,
    number: usize,
    count: usize,
}

#[derive(serde::Deserialize)]
struct Difference {
    count: usize,
    total: usize,
    #[serde(default)]
    regions: Vec<[usize; 4]>,
}

fn card(
    rows: &mut String,
    platform: &str,
    key: &str,
    caption: &str,
    outcome: &Status,
    output: &Path,
    review: &mut Review,
    context: &str,
) {
    let image = format!("{platform}/{key}");
    let reference = format!("../../tests/ui/screen_gallery/references/{image}.png");
    let has_reference = output.join(&reference).exists();
    let current = format!("{image}.png");
    let captured = !matches!(outcome, Status::MissingCapture);
    if matches!(outcome, Status::Matched) {
        rows.push_str("<article>");
    } else {
        review.number += 1;
        let change_number = review.number;
        let status = match (outcome, has_reference) {
            (Status::MissingCapture, _) => " · Capture failed",
            (Status::Difference, false) => " · Missing reference",
            _ => "",
        };
        write!(review.list, "<li><a data-review href='#change-{change_number}'><span>{context}</span>{caption}{status}</a></li>").unwrap();
        write!(rows, "<article id='change-{change_number}' tabindex='-1'>").unwrap();
    }
    let id = format!("compare-{}", image.replace('/', "-"));
    if matches!(outcome, Status::Difference) && has_reference {
        write!(rows, "<button class='compare-preview' aria-label='Compare changes: {caption}' commandfor='{id}' command='show-modal'>").unwrap();
        preview(rows, &current, caption);
        rows.push_str("</button>");
    } else if captured {
        preview(rows, &current, caption);
    } else if has_reference {
        preview(rows, &reference, "Last reference");
    }
    write!(rows, "<p>{caption}</p>").unwrap();

    match (outcome, has_reference) {
        (Status::Matched, _) => {}
        (Status::MissingCapture, _) => rows.push_str("<strong>Capture failed</strong>"),
        (Status::Difference, false) => rows.push_str("<strong>Missing reference</strong>"),
        (Status::Difference, true) => {
            write!(rows, "<button class='compare' commandfor='{id}' command='show-modal'>Compare changes</button>").unwrap();
            let number = review.number;
            let count = review.count;
            write!(rows, "<dialog closedby='any' id='{id}' aria-labelledby='{id}-title'><header><div><p>{context}</p><h2 id='{id}-title'>{caption}</h2></div><button class='close' commandfor='{id}' command='close' aria-label='Close' autofocus>×</button></header><div class='controls'>").unwrap();
            let diff = format!("{image}.diff.png");
            let mut layers = String::new();
            for (class, label, path) in [
                ("before-image", "Before", &reference),
                ("after-image", "After", &current),
                ("diff-image", "Pixel difference", &diff),
            ] {
                if output.join(path).is_file() {
                    write!(
                        layers,
                        "<div class='{class}'><img alt='{label}' src='{path}'></div>"
                    )
                    .unwrap();
                }
            }
            if output.join(&diff).is_file() {
                rows.push_str("<label><input type='checkbox' class='show-diff'> Diff</label>");
            }
            let metadata = output.join(format!("{image}.diff.json"));
            if let Some(summary) = fs::read(metadata)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Difference>(&bytes).ok())
            {
                let percent = 100.0 * summary.count as f64 / summary.total as f64;
                if percent < 0.01 {
                    rows.push_str("<span>&lt;0.01% changed</span>");
                } else {
                    write!(rows, "<span>{percent:.2}% changed</span>").unwrap();
                }
                if !summary.regions.is_empty() {
                    rows.push_str("<label><input type='checkbox' class='show-markers' checked> Markers</label>");
                }
                for [x, y, w, h] in summary.regions {
                    write!(layers, "<i aria-hidden='true' class='marker' data-x='{x}' data-y='{y}' data-w='{w}' data-h='{h}'></i>").unwrap();
                }
            }
            write!(rows, "</div><div class='viewport'><div class='frame'>{layers}<div class='labels'><button class='before'>Before</button><button class='after'>After</button></div><div class='divider' aria-hidden='true'></div><input class='split' type='range' min='0' max='1000' value='500' aria-label='Before and after divider'></div>").unwrap();
            write!(rows, "</div><footer><span>{number} of {count}</span>").unwrap();
            if number > 1 {
                write!(
                    rows,
                    "<a data-review href='#change-{}'>Previous change</a>",
                    number - 1
                )
                .unwrap();
            }
            if number < count {
                write!(
                    rows,
                    "<a data-review href='#change-{}'>Next change</a>",
                    number + 1
                )
                .unwrap();
            }
            rows.push_str("</footer></dialog>");
        }
    }
    if !matches!(outcome, Status::Matched) && review.number < review.count {
        write!(
            rows,
            " <a class='next' href='#change-{}'>Next change</a>",
            review.number + 1
        )
        .unwrap();
    }
    rows.push_str("</article>");
}

fn preview(rows: &mut String, path: &str, description: &str) {
    write!(rows, "<img alt='{description}' src='{path}'>").unwrap();
}
