//! Cross-file state: duplicate blocks, interfaces with one implementation,
//! and dependency manifests (package.json, requirements, pyproject).

use crate::rules::{Finding, RuleId};
use regex::Regex;
use serde_json::Value;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const NODE_BUILTINS: &[&str] = &[
    "assert",
    "async_hooks",
    "buffer",
    "child_process",
    "cluster",
    "console",
    "constants",
    "crypto",
    "dgram",
    "diagnostics_channel",
    "dns",
    "domain",
    "events",
    "fs",
    "http",
    "http2",
    "https",
    "inspector",
    "module",
    "net",
    "os",
    "path",
    "perf_hooks",
    "process",
    "punycode",
    "querystring",
    "readline",
    "repl",
    "stream",
    "string_decoder",
    "sys",
    "timers",
    "tls",
    "trace_events",
    "tty",
    "url",
    "util",
    "v8",
    "vm",
    "wasi",
    "worker_threads",
    "zlib",
    "test",
];

const PY_STDLIB: &[&str] = &[
    "__future__",
    "_typeshed",
    "abc",
    "aifc",
    "argparse",
    "array",
    "ast",
    "asyncio",
    "atexit",
    "base64",
    "bdb",
    "binascii",
    "bisect",
    "builtins",
    "bz2",
    "calendar",
    "cgi",
    "cmath",
    "cmd",
    "code",
    "codecs",
    "collections",
    "colorsys",
    "compileall",
    "concurrent",
    "configparser",
    "contextlib",
    "contextvars",
    "copy",
    "copyreg",
    "cProfile",
    "csv",
    "ctypes",
    "curses",
    "dataclasses",
    "datetime",
    "dbm",
    "decimal",
    "difflib",
    "dis",
    "doctest",
    "email",
    "encodings",
    "enum",
    "errno",
    "faulthandler",
    "fcntl",
    "filecmp",
    "fileinput",
    "fnmatch",
    "fractions",
    "ftplib",
    "functools",
    "gc",
    "getopt",
    "getpass",
    "gettext",
    "glob",
    "graphlib",
    "grp",
    "gzip",
    "hashlib",
    "heapq",
    "hmac",
    "html",
    "http",
    "imaplib",
    "importlib",
    "inspect",
    "io",
    "ipaddress",
    "itertools",
    "json",
    "keyword",
    "linecache",
    "locale",
    "logging",
    "lzma",
    "mailbox",
    "marshal",
    "math",
    "mimetypes",
    "mmap",
    "multiprocessing",
    "netrc",
    "numbers",
    "operator",
    "optparse",
    "os",
    "pathlib",
    "pdb",
    "pickle",
    "pkgutil",
    "platform",
    "plistlib",
    "poplib",
    "posix",
    "pprint",
    "profile",
    "pstats",
    "pty",
    "pwd",
    "py_compile",
    "pydoc",
    "queue",
    "quopri",
    "random",
    "re",
    "readline",
    "reprlib",
    "resource",
    "rlcompleter",
    "runpy",
    "sched",
    "secrets",
    "select",
    "selectors",
    "shelve",
    "shlex",
    "shutil",
    "signal",
    "site",
    "smtplib",
    "socket",
    "socketserver",
    "sqlite3",
    "ssl",
    "stat",
    "statistics",
    "string",
    "stringprep",
    "struct",
    "subprocess",
    "symtable",
    "sys",
    "sysconfig",
    "syslog",
    "tabnanny",
    "tarfile",
    "tempfile",
    "termios",
    "textwrap",
    "threading",
    "time",
    "timeit",
    "tkinter",
    "token",
    "tokenize",
    "tomllib",
    "trace",
    "traceback",
    "tracemalloc",
    "tty",
    "turtle",
    "types",
    "typing",
    "unicodedata",
    "unittest",
    "urllib",
    "uuid",
    "venv",
    "warnings",
    "wave",
    "weakref",
    "webbrowser",
    "winreg",
    "wsgiref",
    "xml",
    "xmlrpc",
    "zipapp",
    "zipfile",
    "zipimport",
    "zlib",
    "zoneinfo",
];

const PY_ALIASES: &[(&str, &str)] = &[
    ("yaml", "pyyaml"),
    ("cv2", "opencv-python"),
    ("pil", "pillow"),
    ("sklearn", "scikit-learn"),
    ("bs4", "beautifulsoup4"),
    ("dotenv", "python-dotenv"),
    ("jwt", "pyjwt"),
    ("dateutil", "python-dateutil"),
    ("attr", "attrs"),
    ("crypto", "pycryptodome"),
    ("magic", "python-magic"),
    ("serial", "pyserial"),
    ("jose", "python-jose"),
    ("multipart", "python-multipart"),
    ("docx", "python-docx"),
    ("pptx", "python-pptx"),
    ("fitz", "pymupdf"),
    ("googleapiclient", "google-api-python-client"),
    ("telegram", "python-telegram-bot"),
    ("slugify", "python-slugify"),
    ("git", "gitpython"),
    ("mysqldb", "mysqlclient"),
    ("skimage", "scikit-image"),
];

static RX_REQ_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)^[\s"']*([A-Za-z0-9][A-Za-z0-9._-]*)\s*(?:\[[^\]]*\])?\s*(?:[<>=!~;@"',]|$)"#).unwrap()
});
static RX_REQ_QUOTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"["']([A-Za-z0-9][A-Za-z0-9._-]*)\s*(?:\[[^\]]*\])?\s*[<>=!~;"']"#).unwrap());
static RX_JSON_COMMENTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)//[^\n]*|/\*.*?\*/").unwrap());
static RX_TRAILING_COMMA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r",(\s*[}\]])").unwrap());
static RX_TOML_HEADER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\[+([^\]]+)\]+\s*$").unwrap());
static RX_TOML_KEY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*([A-Za-z0-9_-]+)\s*(\.|=)").unwrap());
static RX_PARAM_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^[\w$?]+\s*[:?]\s*[^=;(){}]+(=\s*[^;(){}]+)?[,;]?$|^[\w$.\[\]'"]+,?$"#).unwrap());
static RX_PUNCT_ONLY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[{}()\[\];,:]+$").unwrap());
static RX_WS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

const WINDOW: usize = 6;
const MIN_WINDOW_CHARS: usize = 160;

pub struct Context {
    root: PathBuf,
    /// Manifest lookups never climb above the repository root (None outside git).
    git_root: Option<PathBuf>,
    interfaces: BTreeMap<String, (String, usize, usize)>,
    implementations: HashMap<String, usize>,
    blocks: HashMap<u64, (String, usize)>,
    dup_findings: Vec<Finding>,
    pkg_cache: HashMap<PathBuf, Option<HashSet<String>>>,
    alias_cache: HashMap<PathBuf, Vec<String>>,
    py_cache: HashMap<PathBuf, HashSet<String>>,
    rust_cache: HashMap<PathBuf, HashSet<String>>,
    workspace: Option<HashSet<String>>,
}

impl Context {
    pub fn new(root: &Path) -> Self {
        let git_root = crate::git::toplevel(root).and_then(|p| p.canonicalize().ok());
        Context {
            root: root.to_path_buf(),
            git_root,
            interfaces: BTreeMap::new(),
            implementations: HashMap::new(),
            blocks: HashMap::new(),
            dup_findings: Vec::new(),
            pkg_cache: HashMap::new(),
            alias_cache: HashMap::new(),
            py_cache: HashMap::new(),
            rust_cache: HashMap::new(),
            workspace: None,
        }
    }

    pub fn add_interface(&mut self, name: &str, path: &str, line: usize, col: usize) {
        self.interfaces.entry(name.to_string()).or_insert((path.to_string(), line, col));
    }

    pub fn add_implementation(&mut self, name: &str) {
        *self.implementations.entry(name.to_string()).or_insert(0) += 1;
    }

    // ---------------------------------------------------------------- duplication

    pub fn add_blocks(&mut self, path: &str, code_lines: &BTreeMap<usize, &str>) {
        if crate::is_test_path(path) {
            return;
        }
        let norm: Vec<(usize, String)> = code_lines
            .iter()
            .map(|(ln, l)| (*ln, RX_WS.replace_all(l.trim(), " ").to_string()))
            .filter(|(_, s)| {
                s.len() >= 4
                    && !RX_PUNCT_ONLY.is_match(s)
                    && !s.starts_with("import ")
                    && !s.starts_with("from ")
                    && !s.starts_with("export {")
                    && !s.starts_with('@')
                    && !s.starts_with('#')
                    && !s.starts_with("//")
                    && !RX_PARAM_LINE.is_match(s)
            })
            .collect();
        let mut k = 0;
        while k + WINDOW <= norm.len() {
            let window = &norm[k..k + WINDOW];
            let joined: String = window.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>().join("\n");
            if joined.len() < MIN_WINDOW_CHARS {
                k += 1;
                continue;
            }
            let mut h = DefaultHasher::new();
            joined.hash(&mut h);
            let key = h.finish();
            match self.blocks.get(&key) {
                None => {
                    self.blocks.insert(key, (path.to_string(), window[0].0));
                    k += 1;
                }
                Some((p, l)) if p == path && l.abs_diff(window[0].0) < WINDOW => k += 1,
                Some((p, l)) => {
                    let rel = crate::rel(Path::new(p), &self.root);
                    self.dup_findings.push(Finding::new(
                        path,
                        window[0].0,
                        1,
                        RuleId::SL060,
                        format!("Duplicate of {rel}:{l}"),
                    ));
                    k += WINDOW;
                }
            }
        }
    }

    /// Cross-file findings, available once every file has been analyzed.
    pub fn finalize(&mut self) -> Vec<Finding> {
        let mut out = std::mem::take(&mut self.dup_findings);
        for (name, (path, l, c)) in &self.interfaces {
            if self.implementations.get(name) == Some(&1) {
                out.push(Finding::new(path, *l, *c, RuleId::SL051, format!("\"{name}\" has a single implementation")));
            }
        }
        out
    }

    // ---------------------------------------------------------------- manifests

    fn walk_up(&self, start: &Path, names: &[&str]) -> Option<PathBuf> {
        let start = start.canonicalize().ok()?;
        let mut d = if start.is_dir() { start } else { start.parent()?.to_path_buf() };
        loop {
            if names.iter().any(|n| d.join(n).exists()) {
                return Some(d);
            }
            if Some(&d) == self.git_root.as_ref() || !d.pop() {
                return None;
            }
        }
    }

    fn read_deps(pkg_json: &Path) -> Option<(HashSet<String>, Option<String>)> {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(pkg_json).ok()?).ok()?;
        let mut deps = HashSet::new();
        for k in ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"] {
            if let Some(o) = v.get(k).and_then(Value::as_object) {
                deps.extend(o.keys().cloned());
            }
        }
        Some((deps, v.get("name").and_then(Value::as_str).map(String::from)))
    }

    fn ts_deps(&mut self, file: &Path) -> Option<HashSet<String>> {
        let d = self.walk_up(file, &["package.json"])?;
        if !self.pkg_cache.contains_key(&d) {
            let deps = Self::read_deps(&d.join("package.json")).map(|(mut deps, name)| {
                deps.extend(name);
                // monorepo: dependencies declared at any ancestor up to the git root are visible
                let mut up = d.clone();
                while Some(&up) != self.git_root.as_ref() && up.pop() {
                    if let Some((more, _)) = Self::read_deps(&up.join("package.json")) {
                        deps.extend(more);
                    }
                }
                deps
            });
            self.pkg_cache.insert(d.clone(), deps);
        }
        self.pkg_cache[&d].clone()
    }

    fn workspace_names(&mut self) -> &HashSet<String> {
        if self.workspace.is_none() {
            let mut names = HashSet::new();
            let base = self.git_root.clone().unwrap_or_else(|| self.root.clone());
            for e in ignore::WalkBuilder::new(base).build().flatten() {
                if e.file_name() == "package.json"
                    && let Some((_, Some(n))) = Self::read_deps(e.path())
                {
                    names.insert(n);
                }
            }
            self.workspace = Some(names);
        }
        self.workspace.as_ref().unwrap()
    }

    fn ts_aliases(&mut self, file: &Path) -> Vec<String> {
        let Some(d) = self.walk_up(file, &["tsconfig.json", "jsconfig.json"]) else {
            return vec![];
        };
        if let Some(a) = self.alias_cache.get(&d) {
            return a.clone();
        }
        let mut prefixes = Vec::new();
        for n in ["tsconfig.json", "jsconfig.json"] {
            let Ok(raw) = std::fs::read_to_string(d.join(n)) else {
                continue;
            };
            let cleaned = RX_TRAILING_COMMA.replace_all(&RX_JSON_COMMENTS.replace_all(&raw, ""), "$1").to_string();
            let Ok(v) = serde_json::from_str::<Value>(&cleaned) else {
                continue;
            };
            let co = &v["compilerOptions"];
            if let Some(paths) = co["paths"].as_object() {
                prefixes.extend(paths.keys().map(|k| k.trim_end_matches('*').to_string()));
            }
            if let Some(base) = co["baseUrl"].as_str()
                && let Ok(rd) = std::fs::read_dir(d.join(base))
            {
                prefixes.extend(rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()));
            }
        }
        self.alias_cache.insert(d, prefixes.clone());
        prefixes
    }

    /// Package name when `spec` is a bare import not declared in the nearest package.json.
    pub fn ts_import_missing(&mut self, file: &str, spec: &str) -> Option<String> {
        let pkg = if spec.starts_with('@') {
            spec.splitn(3, '/').take(2).collect::<Vec<_>>().join("/")
        } else {
            spec.split('/').next().unwrap_or(spec).to_string()
        };
        if NODE_BUILTINS.contains(&pkg.as_str())
            || spec.starts_with(['@', '~', '#', '$']) && spec.chars().nth(1) == Some('/')
        {
            return None;
        }
        let path = Path::new(file);
        let declared = self.ts_deps(path)?;
        if declared.contains(&pkg) || declared.contains(&format!("@types/{pkg}")) {
            return None;
        }
        let aliases = self.ts_aliases(path);
        if aliases.iter().any(|p| !p.is_empty() && (spec == p.trim_end_matches('/') || spec.starts_with(p.as_str()))) {
            return None;
        }
        if self.workspace_names().contains(&pkg) {
            return None;
        }
        Some(pkg)
    }

    fn py_deps(&mut self, file: &Path) -> Option<HashSet<String>> {
        let names = ["pyproject.toml", "requirements.txt", "setup.py", "setup.cfg", "Pipfile"];
        let d = self.walk_up(file, &names)?;
        if !self.py_cache.contains_key(&d) {
            let mut text = String::new();
            let mut files: Vec<PathBuf> = std::fs::read_dir(&d)
                .map(|rd| {
                    rd.flatten()
                        .map(|e| e.path())
                        .filter(|p| {
                            p.file_name()
                                .and_then(|n| n.to_str())
                                .is_some_and(|n| n.starts_with("requirements") && n.ends_with(".txt"))
                        })
                        .collect()
                })
                .unwrap_or_default();
            files.extend(["pyproject.toml", "setup.py", "setup.cfg", "Pipfile"].iter().map(|n| d.join(n)));
            for f in files {
                if let Ok(t) = std::fs::read_to_string(&f) {
                    text.push('\n');
                    text.push_str(&t);
                }
            }
            let norm = |s: &str| s.to_lowercase().replace(['_', '.'], "-");
            let mut deps: HashSet<String> = RX_REQ_LINE.captures_iter(&text).map(|c| norm(&c[1])).collect();
            deps.extend(RX_REQ_QUOTED.captures_iter(&text).map(|c| norm(&c[1])));
            self.py_cache.insert(d.clone(), deps);
        }
        self.py_cache.get(&d).cloned()
    }

    fn py_local(&self, file: &Path, top: &str) -> bool {
        let mut dirs: Vec<PathBuf> = vec![self.root.clone(), self.root.join("src")];
        if let Some(g) = &self.git_root {
            dirs.extend([g.clone(), g.join("src")]);
        }
        dirs.extend(file.ancestors().skip(1).take(5).map(Path::to_path_buf));
        dirs.iter().any(|d| d.join(top).is_dir() || d.join(format!("{top}.py")).exists())
    }

    pub fn python_import_missing(&mut self, file: &str, top: &str) -> bool {
        if top.is_empty() || PY_STDLIB.contains(&top) {
            return false;
        }
        let path = Path::new(file);
        let Some(declared) = self.py_deps(path) else {
            return false;
        };
        if self.py_local(path, top) {
            return false;
        }
        let key = top.to_lowercase().replace('_', "-");
        let alias = PY_ALIASES.iter().find(|(k, _)| *k == top.to_lowercase()).map(|(_, v)| v.to_string());
        let cands: Vec<String> = std::iter::once(key).chain(alias).collect();
        !cands.iter().any(|c| declared.contains(c) || declared.iter().any(|d| d.starts_with(c.as_str())))
    }

    // ---------------------------------------------------------------- Cargo

    /// Dependency and package names declared in one Cargo.toml, normalized to `snake_case`.
    fn cargo_names(manifest: &Path) -> HashSet<String> {
        let Ok(text) = std::fs::read_to_string(manifest) else {
            return HashSet::new();
        };
        let mut names = HashSet::new();
        let mut section = String::new();
        for line in text.lines() {
            if let Some(h) = RX_TOML_HEADER.captures(line) {
                section = h[1].trim().to_string();
                // [dependencies.serde] style tables
                if let Some((table, dep)) = section.rsplit_once('.')
                    && table.ends_with("dependencies")
                {
                    names.insert(dep.trim_matches('"').replace('-', "_"));
                }
                continue;
            }
            let Some(k) = RX_TOML_KEY.captures(line) else {
                continue;
            };
            if section.ends_with("dependencies") || (section == "package" && &k[1] == "name") {
                let key = if section == "package" {
                    line.split('=').nth(1).unwrap_or("").trim().trim_matches('"').to_string()
                } else {
                    k[1].to_string()
                };
                names.insert(key.replace('-', "_"));
            }
        }
        names
    }

    /// True when `first` (the first path segment of a `use`) is an external crate missing from Cargo.toml.
    pub fn rust_crate_missing(&mut self, file: &str, first: &str, local_mods: &HashSet<String>) -> bool {
        const BUILTIN: &[&str] = &["std", "core", "alloc", "proc_macro", "test", "crate", "self", "super"];
        if BUILTIN.contains(&first) || first.starts_with(|c: char| c.is_ascii_uppercase()) || local_mods.contains(first)
        {
            return false;
        }
        let path = Path::new(file);
        let Some(crate_dir) = self.walk_up(path, &["Cargo.toml"]) else {
            return false;
        };
        let file_dir = path.canonicalize().ok().and_then(|p| p.parent().map(Path::to_path_buf));
        let module_dirs = [Some(crate_dir.join("src")), file_dir];
        if module_dirs.iter().flatten().any(|d| d.join(format!("{first}.rs")).exists() || d.join(first).is_dir()) {
            return false;
        }
        if !self.rust_cache.contains_key(&crate_dir) {
            let mut names = Self::cargo_names(&crate_dir.join("Cargo.toml"));
            let mut up = crate_dir.clone();
            while Some(&up) != self.git_root.as_ref() && up.pop() {
                names.extend(Self::cargo_names(&up.join("Cargo.toml")));
            }
            let base = self.git_root.clone().unwrap_or_else(|| crate_dir.clone());
            for e in ignore::WalkBuilder::new(base).build().flatten() {
                if e.file_name() == "Cargo.toml" {
                    names.extend(Self::cargo_names(e.path()));
                }
            }
            self.rust_cache.insert(crate_dir.clone(), names);
        }
        !self.rust_cache[&crate_dir].contains(first)
    }
}
