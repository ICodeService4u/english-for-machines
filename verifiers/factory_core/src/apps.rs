//! The simulated apps of a task. Design issue 3. scripts/aqc/CONTRACT.md, the part Apps, and helpdesk/apps.md.
//!
//! An app is a spec in factory/apps/NAME.json and a state. The state is a set of tables of records, each record a map
//! of a column to a text. The start state comes from world files of the snapshot. The solver reaches it only through
//! the tools of the app, which list, find, and get records, and set or create them. The same code runs a tool during
//! a task and grades the state after, so the two never disagree. Each call writes 1 line of the action log, with its
//! tool, its arguments, and whether it held. An app never works out an answer. It shows records, not conclusions, and
//! it takes a wrong action that is valid, as a real app would, with no warning. It gives no count of records, so a
//! screen never states a count that a task asks for.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::json::{canonical, parse, Json};
use crate::working::csv_rows;

/// The rows a page of list or find shows.
pub const PAGE: usize = 25;
/// The folder of the apps in a task, in a bundle, and in a reply folder of the factory.
pub const APPS: &str = "apps";
/// The folder of the app states inside a reply folder the factory makes. A solver never sees one.
pub const REPLY_APPS: &str = ".apps";
pub const SPEC: &str = "spec.json";
pub const START: &str = "start.json";
pub const STATE: &str = "state.json";
pub const LOG: &str = "log.jsonl";

#[derive(Clone, Debug)]
pub struct Table {
    pub name: String,
    /// World paths from the snapshot folder. The last part may hold 1 star, like world/lab/samples_*.csv.
    pub sources: Vec<String>,
    pub key: String,
    pub columns: Vec<String>,
    /// The columns a tool may set, each with its rule. enum values, a ref to the key of a table, text, number, or date.
    pub writable: Vec<(String, Rule)>,
    /// The prefix of the key of a record a tool creates, like DQ, and the digits after it.
    pub id_prefix: String,
    pub id_digits: usize,
}

#[derive(Clone, Debug)]
pub enum Rule {
    Enum(Vec<String>),
    Ref(String),
    Text,
    Number,
    Date,
}

#[derive(Clone, Debug)]
pub struct Tool {
    pub name: String,
    pub kind: String,
    pub table: String,
    /// The columns a find may filter on, or a set or a create may write.
    pub fields: Vec<String>,
    pub about: String,
}

#[derive(Clone, Debug)]
pub struct Spec {
    pub name: String,
    pub title: String,
    pub enabled: bool,
    pub tables: Vec<Table>,
    pub tools: Vec<Tool>,
}

fn strs(j: Option<&Json>) -> Vec<String> {
    j.map(|a| a.as_arr().iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn text(j: &Json, k: &str) -> String {
    j.get(k).and_then(Json::as_str).unwrap_or("").to_string()
}

/// A column that names what replaces a record, or marks a record current, latest, or valid, like replaces or
/// superseded_by. It settles a superseded source trap on the desk, so no app holds one. Design issue 12 of the Owner.
pub fn successor_column(name: &str) -> bool {
    const PARTS: [&str; 15] = ["replaces", "replaced", "replacement", "supersedes", "superseded", "successor",
                               "predecessor", "current", "latest", "newest", "valid", "obsolete", "deprecated",
                               "outdated", "stale"];
    name.split('_').any(|p| PARTS.contains(&p.to_ascii_lowercase().as_str()))
}

impl Spec {
    pub fn parse(src: &str) -> Result<Spec, String> {
        let j = parse(src)?;
        let mut tables = Vec::new();
        for t in j.get("tables").map(Json::as_arr).unwrap_or(&[]) {
            let mut writable = Vec::new();
            for (col, r) in t.get("writable").map(Json::as_obj).unwrap_or(&[]) {
                let rule = if let Some(v) = r.get("enum") {
                    Rule::Enum(strs(Some(v)))
                } else if let Some(v) = r.get("ref").and_then(Json::as_str) {
                    Rule::Ref(v.to_string())
                } else {
                    match r.get("type").and_then(Json::as_str) {
                        Some("number") => Rule::Number,
                        Some("date") => Rule::Date,
                        Some("text") => Rule::Text,
                        _ => return Err(format!("the column {} of the table {} has no rule", col, text(t, "name"))),
                    }
                };
                writable.push((col.clone(), rule));
            }
            tables.push(Table {
                name: text(t, "name"),
                sources: strs(t.get("sources")),
                key: text(t, "key"),
                columns: strs(t.get("columns")),
                writable,
                id_prefix: text(t, "id_prefix"),
                id_digits: t.get("id_digits").and_then(|n| if let Json::Num(x) = n { x.parse().ok() } else { None }).unwrap_or(4),
            });
        }
        let tools = j.get("tools").map(Json::as_arr).unwrap_or(&[]).iter().map(|t| Tool {
            name: text(t, "name"),
            kind: text(t, "kind"),
            table: text(t, "table"),
            fields: strs(t.get("fields")),
            about: text(t, "about"),
        }).collect();
        let s = Spec { name: text(&j, "name"), title: text(&j, "title"), enabled: j.get("enabled").and_then(Json::as_bool).unwrap_or(false), tables, tools };
        s.validate()?;
        Ok(s)
    }

    fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() || !self.name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') {
            return Err(format!("the app name {} is not lower case letters and underscores", self.name));
        }
        for t in &self.tables {
            if !t.columns.contains(&t.key) {
                return Err(format!("the table {} lacks its key column {}", t.name, t.key));
            }
            if let Some(c) = t.columns.iter().find(|c| successor_column(c)) {
                return Err(format!("the column {} of the table {} says which record replaces another or which counts. \
                                    A rule of the company says that, never the data", c, t.name));
            }
            for (c, r) in &t.writable {
                if !t.columns.contains(c) || c == &t.key {
                    return Err(format!("the table {} can not write the column {}", t.name, c));
                }
                if let Rule::Ref(x) = r {
                    if self.table(x).is_none() {
                        return Err(format!("the column {} of the table {} refers to the table {}, which the app lacks", c, t.name, x));
                    }
                }
            }
        }
        for tool in &self.tools {
            let Some(t) = self.table(&tool.table) else {
                return Err(format!("the tool {} names the table {}, which the app lacks", tool.name, tool.table));
            };
            if !matches!(tool.kind.as_str(), "list" | "find" | "get" | "set" | "create") {
                return Err(format!("the tool {} has the kind {}, not list, find, get, set, or create", tool.name, tool.kind));
            }
            for f in &tool.fields {
                let ok = match tool.kind.as_str() {
                    "find" => t.columns.contains(f),
                    "set" | "create" => t.writable.iter().any(|(c, _)| c == f),
                    _ => false,
                };
                if !ok {
                    return Err(format!("the tool {} names the field {}, which it can not use", tool.name, f));
                }
            }
            if tool.kind == "create" && t.id_prefix.is_empty() {
                return Err(format!("the tool {} creates records of {}, which has no id_prefix", tool.name, t.name));
            }
        }
        Ok(())
    }

    pub fn table(&self, name: &str) -> Option<&Table> {
        self.tables.iter().find(|t| t.name == name)
    }

    pub fn tool(&self, name: &str) -> Option<&Tool> {
        self.tools.iter().find(|t| t.name == name)
    }

    /// Every world path of the snapshot that feeds the app, in order. These leave the surface.
    pub fn source_files(&self, snapshot: &Path) -> Vec<String> {
        let mut out = Vec::new();
        for t in &self.tables {
            for s in &t.sources {
                for p in expand(snapshot, s) {
                    if !out.contains(&p) {
                        out.push(p);
                    }
                }
            }
        }
        out
    }
}

/// The world paths a source names, a plain path, or every file that matches its 1 star, in name order.
pub fn expand(snapshot: &Path, source: &str) -> Vec<String> {
    let (dir, name) = source.rsplit_once('/').unwrap_or(("", source));
    if !name.contains('*') {
        return if snapshot.join(source).is_file() { vec![source.to_string()] } else { Vec::new() };
    }
    let (pre, post) = name.split_once('*').unwrap_or((name, ""));
    let mut names: Vec<String> = std::fs::read_dir(snapshot.join(dir)).map(|d| d.flatten()
        .filter(|e| e.path().is_file() && !e.path().is_symlink())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(pre) && n.ends_with(post) && n.len() >= pre.len() + post.len())
        .collect()).unwrap_or_default();
    names.sort();
    names.into_iter().map(|n| format!("{}/{}", dir, n)).collect()
}

/// True when a world path matches a source of a table, a plain path or 1 star in its last part.
pub fn source_matches(source: &str, path: &str) -> bool {
    let (sd, sn) = source.rsplit_once('/').unwrap_or(("", source));
    let (pd, pn) = path.rsplit_once('/').unwrap_or(("", path));
    if sd != pd {
        return false;
    }
    match sn.split_once('*') {
        None => sn == pn,
        Some((pre, post)) => pn.len() >= pre.len() + post.len() && pn.starts_with(pre) && pn.ends_with(post),
    }
}

/// The specs of factory/apps, by name.
pub fn load_specs(dir: &Path) -> Result<BTreeMap<String, Spec>, String> {
    let mut out = BTreeMap::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return Ok(out) };
    let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    paths.sort();
    for p in paths {
        let src = std::fs::read_to_string(&p).map_err(|e| format!("{} can not be read, {}", p.display(), e))?;
        let s = Spec::parse(&src).map_err(|e| format!("{} is not a sound app spec, since {}", p.display(), e))?;
        out.insert(s.name.clone(), s);
    }
    Ok(out)
}

/// The folder factory/apps of the repo of a snapshot folder, ROOT/snapshots/SNN_YYYY_QN.
/// The environment variable FACTORY_APPS names it instead, as the factory engine sets it, since a tier builds on an
/// overlay folder outside the repo.
pub fn specs_dir(snapshot: &Path) -> PathBuf {
    match std::env::var_os("FACTORY_APPS") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => snapshot.join("../../factory/apps"),
    }
}

/// The table of an app as the text of a CSV file, its key column first, for a path app/APP/TABLE.csv. A step or a
/// trap of a seed names an app record by it, like app/lims/samples.csv row SM0001 column status, as it names a
/// world file. The table is its start state on the snapshot. Design issue 3, the clarification of the Owner.
pub fn table_csv(snapshot: &Path, rel: &str) -> Option<String> {
    let rest = rel.strip_prefix("app/")?;
    let (app, file) = rest.split_once('/')?;
    let table = file.strip_suffix(".csv")?;
    let spec = Spec::parse(&std::fs::read_to_string(specs_dir(snapshot).join(format!("{}.json", app))).ok()?).ok()?;
    let t = spec.table(table)?;
    let state = start_state(&spec, snapshot).ok()?;
    let mut cols = vec![t.key.clone()];
    cols.extend(t.columns.iter().filter(|c| *c != &t.key).cloned());
    let mut rows = vec![cols.clone()];
    for r in state.tables.get(table).map(Vec::as_slice).unwrap_or(&[]) {
        rows.push(cols.iter().map(|c| r.get(c).cloned().unwrap_or_default()).collect());
    }
    Some(crate::surface::csv_text(&rows))
}

pub type Row = BTreeMap<String, String>;

/// The state of an app, its tables of records in order.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub tables: BTreeMap<String, Vec<Row>>,
}

impl State {
    pub fn to_json(&self) -> Json {
        Json::Obj(vec![("tables".into(), Json::Obj(self.tables.iter().map(|(t, rows)| {
            (t.clone(), Json::Arr(rows.iter().map(row_json).collect()))
        }).collect()))])
    }

    pub fn from_json(j: &Json) -> State {
        let mut tables = BTreeMap::new();
        for (t, rows) in j.get("tables").map(Json::as_obj).unwrap_or(&[]) {
            tables.insert(t.clone(), rows.as_arr().iter().map(|r| r.as_obj().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect()).collect());
        }
        State { tables }
    }

    pub fn record(&self, table: &str, key_col: &str, key: &str) -> Option<&Row> {
        self.tables.get(table)?.iter().find(|r| r.get(key_col).map(String::as_str) == Some(key))
    }
}

fn row_json(r: &Row) -> Json {
    Json::Obj(r.iter().map(|(k, v)| (k.clone(), Json::Str(v.clone()))).collect())
}

/// The start state of an app on a snapshot, from its source files. A row keeps the columns of the spec, blank where a
/// file lacks one.
pub fn start_state(spec: &Spec, snapshot: &Path) -> Result<State, String> {
    let mut tables = BTreeMap::new();
    for t in &spec.tables {
        let mut rows = Vec::new();
        for src in &t.sources {
            for rel in expand(snapshot, src) {
                let text = std::fs::read_to_string(snapshot.join(&rel)).map_err(|e| format!("{} can not be read, {}", rel, e))?;
                let all = csv_rows(&text.replace("\r\n", "\n"));
                let Some((head, body)) = all.split_first() else { continue };
                if !head.contains(&t.key) {
                    return Err(format!("{} lacks the key column {} of the table {}", rel, t.key, t.name));
                }
                for cells in body {
                    if cells.iter().all(|c| c.trim().is_empty()) {
                        continue;
                    }
                    let mut r = Row::new();
                    for c in &t.columns {
                        let v = head.iter().position(|h| h == c).and_then(|i| cells.get(i)).cloned().unwrap_or_default();
                        r.insert(c.clone(), v);
                    }
                    rows.push(r);
                }
            }
        }
        tables.insert(t.name.clone(), rows);
    }
    Ok(State { tables })
}

/// 1 line of the action log.
pub fn log_line(n: usize, app: &str, tool: &str, args: &[(String, String)], err: Option<&str>) -> Json {
    let mut m = vec![
        ("n".into(), Json::Num(n.to_string())),
        ("tool".into(), Json::Str(format!("{}.{}", app, tool))),
        ("args".into(), Json::Obj(args.iter().map(|(k, v)| (k.clone(), Json::Str(v.clone()))).collect())),
        ("ok".into(), Json::Bool(err.is_none())),
    ];
    if let Some(e) = err {
        m.push(("error".into(), Json::Str(e.to_string())));
    }
    Json::Obj(m)
}

fn ok_date(v: &str) -> bool {
    crate::grade::check_date(v).is_some_and(|(y, m, d)| crate::working::day_number(y as i64, m as i64, d as i64).is_some())
}

fn check_rule(state: &State, spec: &Spec, col: &str, rule: &Rule, v: &str) -> Result<(), String> {
    let good = match rule {
        Rule::Enum(vals) => vals.iter().any(|x| x == v),
        Rule::Ref(t) => spec.table(t).is_some_and(|tt| state.record(t, &tt.key, v).is_some()),
        Rule::Text => !v.contains('\n'),
        Rule::Number => crate::dec::Dec::parse(v).is_some(),
        Rule::Date => ok_date(v),
    };
    if good {
        return Ok(());
    }
    Err(match rule {
        Rule::Enum(vals) => format!("{} takes one of {}", col, vals.join(", ")),
        Rule::Ref(t) => format!("{} takes the key of a record of {}", col, t),
        Rule::Text => format!("{} takes 1 line of text", col),
        Rule::Number => format!("{} takes a number", col),
        Rule::Date => format!("{} takes a date written YYYY/MM/DD", col),
    })
}

fn page_of(args: &[(String, String)]) -> Result<usize, String> {
    match args.iter().find(|(k, _)| k == "page") {
        None => Ok(1),
        Some((_, v)) => v.parse::<usize>().ok().filter(|n| *n >= 1).ok_or_else(|| "page takes a whole number from 1".to_string()),
    }
}

fn page_json(rows: Vec<&Row>, page: usize) -> Json {
    let start = (page - 1) * PAGE;
    let shown: Vec<Json> = rows.iter().skip(start).take(PAGE).map(|r| row_json(r)).collect();
    Json::Obj(vec![
        ("page".into(), Json::Num(page.to_string())),
        ("records".into(), Json::Arr(shown)),
        ("more".into(), Json::Bool(rows.len() > start + PAGE)),
    ])
}

/// Run 1 tool on a state. The state changes only when the tool sets or creates a record and its arguments hold. A
/// tool that does not hold gives the reason and changes nothing.
pub fn call(spec: &Spec, state: &mut State, tool: &str, args: &[(String, String)]) -> Result<Json, String> {
    let t = spec.tool(tool).ok_or_else(|| format!("the app {} has no tool {}", spec.name, tool))?;
    let table = spec.table(&t.table).expect("a validated spec");
    let allowed: Vec<&str> = match t.kind.as_str() {
        "list" => vec!["page"],
        "find" => t.fields.iter().map(String::as_str).chain(["page"]).collect(),
        "get" => vec![table.key.as_str()],
        "set" => t.fields.iter().map(String::as_str).chain([table.key.as_str()]).collect(),
        _ => t.fields.iter().map(String::as_str).collect(),
    };
    for (k, _) in args {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("the tool {} takes {}, not {}", tool, allowed.join(", "), k));
        }
    }
    let arg = |k: &str| args.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let rows = state.tables.get(&table.name).cloned().unwrap_or_default();
    match t.kind.as_str() {
        "list" => Ok(page_json(rows.iter().collect(), page_of(args)?)),
        "find" => {
            let page = page_of(args)?;
            let conds: Vec<&(String, String)> = args.iter().filter(|(k, _)| k != "page").collect();
            if conds.is_empty() {
                return Err(format!("the tool {} needs at least 1 of {}", tool, t.fields.join(", ")));
            }
            Ok(page_json(rows.iter().filter(|r| conds.iter().all(|(k, v)| r.get(k) == Some(v))).collect(), page))
        }
        "get" => {
            let key = arg(&table.key).ok_or_else(|| format!("the tool {} needs {}", tool, table.key))?;
            let r = rows.iter().find(|r| r.get(&table.key) == Some(&key)).ok_or_else(|| format!("{} has no record {}", table.name, key))?;
            Ok(Json::Obj(vec![("record".into(), row_json(r))]))
        }
        "set" => {
            let key = arg(&table.key).ok_or_else(|| format!("the tool {} needs {}", tool, table.key))?;
            let i = rows.iter().position(|r| r.get(&table.key) == Some(&key)).ok_or_else(|| format!("{} has no record {}", table.name, key))?;
            let sets: Vec<&(String, String)> = args.iter().filter(|(k, _)| k != &table.key).collect();
            if sets.is_empty() {
                return Err(format!("the tool {} needs at least 1 of {}", tool, t.fields.join(", ")));
            }
            for (k, v) in &sets {
                let rule = &table.writable.iter().find(|(c, _)| c == k).expect("a writable field").1;
                check_rule(state, spec, k, rule, v)?;
            }
            let rows = state.tables.get_mut(&table.name).expect("the table");
            for (k, v) in sets {
                rows[i].insert(k.clone(), v.clone());
            }
            Ok(Json::Obj(vec![("record".into(), row_json(&rows[i]))]))
        }
        _ => {
            for (k, v) in args {
                let rule = &table.writable.iter().find(|(c, _)| c == k).expect("a writable field").1;
                check_rule(state, spec, k, rule, v)?;
            }
            let next = rows.iter().filter_map(|r| r.get(&table.key)?.strip_prefix(&table.id_prefix)?.parse::<u64>().ok()).max().unwrap_or(0) + 1;
            let key = format!("{}{:0width$}", table.id_prefix, next, width = table.id_digits);
            let mut r: Row = table.columns.iter().map(|c| (c.clone(), String::new())).collect();
            r.insert(table.key.clone(), key);
            for (k, v) in args {
                r.insert(k.clone(), v.clone());
            }
            let out = row_json(&r);
            state.tables.get_mut(&table.name).expect("the table").push(r);
            Ok(Json::Obj(vec![("record".into(), out)]))
        }
    }
}

/// The state and the log of an app in a folder of states, or None when the folder lacks it.
pub fn read_state(dir: &Path, app: &str) -> Option<(State, Vec<Json>)> {
    let text = std::fs::read_to_string(dir.join(app).join(STATE)).ok()?;
    let state = State::from_json(&parse(&text).ok()?);
    let log = std::fs::read_to_string(dir.join(app).join(LOG)).unwrap_or_default()
        .lines().filter(|l| !l.trim().is_empty()).filter_map(|l| parse(l).ok()).collect();
    Some((state, log))
}

pub fn write_state(dir: &Path, app: &str, state: &State, log: &[Json]) -> Result<(), String> {
    let d = dir.join(app);
    crate::surface::write_detached(&d.join(STATE), canonical(&state.to_json()).as_bytes()).map_err(|e| e.to_string())?;
    let lines: String = log.iter().map(|l| format!("{}\n", compact(l))).collect();
    crate::surface::write_detached(&d.join(LOG), lines.as_bytes()).map_err(|e| e.to_string())
}

/// A JSON value on 1 line, keys in the canonical order.
pub fn compact(j: &Json) -> String {
    canonical(j).lines().map(str::trim).collect::<Vec<_>>().join(" ").replace("[ ", "[").replace(" ]", "]").replace("{ ", "{").replace(" }", "}")
}

/// The arguments of a call, from a JSON object of texts or numbers.
pub fn args_of(j: &Json) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    for (k, v) in j.as_obj() {
        let s = match v {
            Json::Str(s) => s.clone(),
            Json::Num(n) => n.clone(),
            Json::Bool(b) => b.to_string(),
            _ => return Err(format!("the argument {} is not a text or a number", k)),
        };
        out.push((k.clone(), s));
    }
    if !matches!(j, Json::Obj(_)) {
        return Err("the arguments are not a JSON object".into());
    }
    Ok(out)
}

/// The command app call. TASK holds apps/APP/spec.json and apps/APP/start.json. STATE holds the state of each app of
/// the run, made from its start on the first call. It runs 1 tool, writes the new state and 1 line of the log, and
/// gives the result, or the reason the tool did not hold.
pub fn cli_call(task: &Path, states: &Path, tool: &str, args_text: &str) -> Result<Result<Json, String>, String> {
    let (app, name) = tool.split_once('.').ok_or_else(|| format!("the tool {} is not APP.TOOL", tool))?;
    let dir = task.join(APPS).join(app);
    let spec = Spec::parse(&std::fs::read_to_string(dir.join(SPEC)).map_err(|_| format!("the task has no app {}", app))?)?;
    let (mut state, mut log) = match read_state(states, app) {
        Some(x) => x,
        None => (State::from_json(&parse(&std::fs::read_to_string(dir.join(START)).map_err(|e| e.to_string())?)?), Vec::new()),
    };
    let args = args_of(&parse(args_text)?)?;
    let got = call(&spec, &mut state, name, &args);
    log.push(log_line(log.len() + 1, app, name, &args, got.as_ref().err().map(String::as_str)));
    write_state(states, app, &state, &log)?;
    Ok(got)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC_TEXT: &str = r#"{"name": "shop", "title": "A shop", "enabled": true,
      "tables": [
        {"name": "items", "sources": ["world/a/items_*.csv"], "key": "item_id", "columns": ["item_id", "name", "kind"]},
        {"name": "orders", "sources": ["world/a/orders.csv"], "key": "order_id", "columns": ["order_id", "item_id", "status", "note"],
         "writable": {"item_id": {"ref": "items"}, "status": {"enum": ["open", "sent"]}, "note": {"type": "text"}},
         "id_prefix": "OR", "id_digits": 3}],
      "tools": [
        {"name": "list_items", "kind": "list", "table": "items"},
        {"name": "find_items", "kind": "find", "table": "items", "fields": ["kind"]},
        {"name": "get_order", "kind": "get", "table": "orders"},
        {"name": "set_order", "kind": "set", "table": "orders", "fields": ["status", "note"]},
        {"name": "new_order", "kind": "create", "table": "orders", "fields": ["item_id", "status"]}]}"#;

    fn snap(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("apps_unit_{}_{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("world/a")).unwrap();
        std::fs::write(d.join("world/a/items_1.csv"), "item_id,name,kind\nI1,Lamp,light\nI2,Desk,wood\n").unwrap();
        std::fs::write(d.join("world/a/items_2.csv"), "item_id,name,kind\nI3,Torch,light\n").unwrap();
        std::fs::write(d.join("world/a/orders.csv"), "order_id,item_id,status,note\nOR001,I1,open,\n").unwrap();
        d
    }

    fn a(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn an_app_starts_from_the_world_and_runs_its_tools() {
        let spec = Spec::parse(SPEC_TEXT).unwrap();
        let d = snap("tools");
        assert_eq!(spec.source_files(&d), vec!["world/a/items_1.csv", "world/a/items_2.csv", "world/a/orders.csv"]);
        let mut s = start_state(&spec, &d).unwrap();
        assert_eq!(s.tables["items"].len(), 3);
        let found = call(&spec, &mut s, "find_items", &a(&[("kind", "light")])).unwrap();
        assert_eq!(found.get("records").unwrap().as_arr().len(), 2);
        assert!(found.get("count").is_none(), "a screen never gives a count");
        assert!(call(&spec, &mut s, "set_order", &a(&[("order_id", "OR001"), ("status", "lost")])).unwrap_err().contains("status takes one of open, sent"));
        assert_eq!(s.tables["orders"][0]["status"], "open");
        call(&spec, &mut s, "set_order", &a(&[("order_id", "OR001"), ("status", "sent")])).unwrap();
        assert_eq!(s.tables["orders"][0]["status"], "sent");
        let made = call(&spec, &mut s, "new_order", &a(&[("item_id", "I3"), ("status", "open")])).unwrap();
        assert_eq!(made.get("record").unwrap().get("order_id").unwrap().as_str(), Some("OR002"));
        assert!(call(&spec, &mut s, "new_order", &a(&[("item_id", "I9")])).unwrap_err().contains("the key of a record of items"));
        assert!(call(&spec, &mut s, "get_order", &a(&[("order_id", "OR009")])).unwrap_err().contains("no record OR009"));
        assert!(call(&spec, &mut s, "set_order", &a(&[("order_id", "OR001"), ("item_id", "I2")])).unwrap_err().contains("takes status, note, order_id, not item_id"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_same_calls_give_the_same_state() {
        let spec = Spec::parse(SPEC_TEXT).unwrap();
        let d = snap("same");
        let run = || {
            let mut s = start_state(&spec, &d).unwrap();
            for (st, n) in [("sent", "a"), ("open", "b")] {
                call(&spec, &mut s, "set_order", &a(&[("order_id", "OR001"), ("status", st), ("note", n)])).unwrap();
            }
            canonical(&s.to_json())
        };
        assert_eq!(run(), run());
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod specs {
    #[test]
    fn each_spec_of_the_room_is_sound_and_every_app_is_open() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps");
        if !dir.is_dir() {
            return;
        }
        let specs = super::load_specs(&dir).unwrap();
        assert_eq!(specs.keys().cloned().collect::<Vec<_>>(), vec!["helpdesk", "intake", "lims", "qc"]);
        // Design issue 3, option 1 of the Owner. No app stays off at founding.
        assert!(specs.values().all(|s| s.enabled), "every app is open");
    }

    /// Design issue 12 of the Owner. No app holds a column that names what replaces a record or which counts.
    #[test]
    fn a_spec_with_a_successor_column_is_refused() {
        for col in ["replaces", "superseded_by", "replaced_by", "is_current", "latest_release", "valid"] {
            let text = format!(r#"{{"name": "shop", "title": "a shop", "enabled": true,
              "tables": [{{"name": "items", "sources": ["world/a/items.csv"], "key": "item_id", "columns": ["item_id", "{}"]}}],
              "tools": []}}"#, col);
            let err = super::Spec::parse(&text).err().unwrap_or_default();
            assert!(err.contains("says which record replaces another or which counts"), "{} {}", col, err);
        }
        for col in ["release_id", "released_on", "flag", "note", "status"] {
            assert!(!super::successor_column(col), "{}", col);
        }
    }
}

#[cfg(test)]
mod paths {
    #[test]
    fn a_step_reads_a_table_of_an_app_by_its_path() {
        let root = std::env::temp_dir().join(format!("apps_paths_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let snap = root.join("snapshots/S01_2024_Q4");
        std::fs::create_dir_all(snap.join("world/a")).unwrap();
        std::fs::create_dir_all(root.join("factory/apps")).unwrap();
        std::fs::write(root.join("factory/apps/shop.json"), r#"{"name": "shop", "title": "a shop", "enabled": true,
          "tables": [{"name": "items", "sources": ["world/a/items_*.csv"], "key": "item_id", "columns": ["name", "item_id", "flag"]}],
          "tools": []}"#).unwrap();
        std::fs::write(snap.join("world/a/items_1.csv"), "item_id,name,flag\nI1,Lamp,ok\n").unwrap();
        std::fs::write(snap.join("world/a/items_2.csv"), "name,item_id\nTorch,I3\n").unwrap();
        let read = crate::seed::snapshot_reader(&snap);
        assert_eq!(read("app/shop/items.csv").unwrap(), "item_id,name,flag\nI1,Lamp,ok\nI3,Torch,\n");
        assert!(read("app/shop/orders.csv").is_none());
        assert!(crate::working::read_cell(&read, "app/shop/items.csv", "I3", "name").is_err(), "a name is not a number");
        let _ = std::fs::remove_dir_all(&root);
    }
}
