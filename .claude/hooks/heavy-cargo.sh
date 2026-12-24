#!/usr/bin/env bash
# PreToolUse hook on Bash (#388): Cargo builds go through scripts/heavy, which takes
# the shared build lock, opens a memory scope and sets the worktree's private target
# (docs/agents/parallel-work.md, "Builds"). In #378's retrospective a bare
# `cargo run` reached the shared target unchecked.
#
# Contract. The command is read once, left to right, as bash would split it:
# - Single quotes, double quotes (with their escapes) and $'...' are read across
#   lines. `#` starting a word comments to the end of the line. A backslash escapes
#   the next character and joins a line to the next.
# - Arithmetic, `((...))` and `$((...))`, `${...}` and array literals are read only
#   for the substitutions in them. A `<<<` here-string opens nothing. `<<` and `<<-`
#   open a heredoc, with or without spaces and with a quoted or escaped delimiter;
#   each body is skipped after the line that opens it, inside a substitution too.
# - Commands split at newlines, `;`, `&`, `&&`, `|`, `||`, `|&`, `(` and `)`.
#   Redirections and their targets are dropped. Only the command word is read, after
#   quote removal, so a word that only mentions cargo, such as an argument, a commit
#   message or a heredoc line, is allowed.
# - Every `$(...)`, backtick and `<(...)`/`>(...)` outside single quotes and heredoc
#   bodies is read as a command of its own, even in a scripts/heavy command, since
#   bash runs it first. So is the literal string of a `sh -c`, a `bash -c` or an
#   `env -S`. In a substitution, the `)` ending a pattern of a `case` that starts a
#   command, or follows a keyword such as `then`, closes nothing.
# - Before the command word, `!`, `{`, `}`, `if`, `then`, `elif`, `else`, `fi`,
#   `while`, `until`, `do`, `done` and `esac`, then assignments, are skipped, and so
#   are these wrappers with their options: env, timeout (and its duration), nice,
#   stdbuf, time, command, exec, sudo, xargs, systemd-run and nohup. `command -v` and
#   `command -V` only ask, and are allowed.
# - A command whose word is a path ending in `scripts/heavy` or `scripts/detached`
#   is allowed whole, unless the command it runs is `scripts/heavy` again, read past
#   its options, assignments and the wrappers above. The inner one asks systemd for the
#   scope name the outer one holds and runs nothing (#560) or, as another process such
#   as `timeout`'s child, waits for the lock the outer one holds. A `heavy` at another
#   path, such as `/tmp/heavy`, is read through like a wrapper.
# - A command whose word is `cargo` or a path ending in `/cargo` is refused, unless it
#   has no subcommand, has -V, --version, -h, --help, --list or --explain before any
#   `--`, or its subcommand is one of these. All but install build nothing: fmt,
#   update, metadata, tree, version, help, search, locate-project, pkgid,
#   generate-lockfile, fetch, verify-project and clean. install builds, but
#   docs/agents/art-tools.md runs it in editor checkouts, which have no
#   scripts/heavy. Aliases (b, c, r, t) and third-party subcommands are refused.
# - It fails open: a payload with no command, or that is not JSON, is allowed.
#
# Not covered (#388): variables, eval, aliases and functions holding a command
# (`$CARGO build`); `bash -c "$cmd"`; `find -exec` and other interpreters; wrappers
# and keywords not named above, such as `coproc`; a `$((` that bash would read as a
# command substitution; a `'$(...)'` in a double-quoted `${...}`, whose quotes bash
# keeps as text and whose substitution it runs; substitutions in unquoted heredoc
# bodies (the global quoted-heredoc hook refuses those bodies); commands other than
# cargo, such as a bare scripts/check; and a scripts/heavy inside another in a
# `bash -c` or `env -S` string.
#
# The cases are .claude/hooks/heavy-cargo-cases.sh, which scripts/check runs.
cmd=$(jq -r '.tool_input.command // empty' 2>/dev/null) || exit 0
[[ -n $cmd ]] || exit 0
refused=$(printf '%s' "$cmd" | awk '
function push(t) { if (nq < 1000) queue[++nq] = t }
function addtok(type, value) { tt[++nt] = type; tv[nt] = value }
function flush() { if (inw) addtok("W", cur); cur = ""; inw = 0; quoted = 0 }
# Each *end function returns the index of the last character of its construct, or
# length + 1 when it is unclosed.
function sqend(s, i,   j) { j = index(substr(s, i), SQ); return j ? i + j - 1 : length(s) + 1 }
# The end of a double-quoted or backtick string whose quote q opened before i.
function qend(s, i, q,   n, c) {
  for (n = length(s); i <= n; i++) {
    c = substr(s, i, 1)
    if (c == "\\") i++
    else if (c == q) return i
  }
  return n + 1
}
# The end of arithmetic from inside its opening `((`.
function arithend(s, i,   n, c, d) {
  d = 2
  for (n = length(s); i <= n; i++) {
    c = substr(s, i, 1)
    if (c == "\\") i++
    else if (c == "(") d++
    else if (c == ")" && --d == 0) return i
  }
  return n + 1
}
# Whether i, at or after first, starts a word.
function wordstart(s, i, first) { return i == first || index(WORDEND, substr(s, i - 1, 1)) }
# Whether the reserved word w is the command word at i, in text that starts at first:
# after a control operator or a keyword such as `then`, not as an argument.
function keywordat(s, i, w, first,   after, j, k) {
  after = substr(s, i + length(w), 1)
  if (substr(s, i, length(w)) != w || !wordstart(s, i, first)) return 0
  if (after != "" && !index(WORDEND ")", after)) return 0
  for (j = i - 1; j >= first && index(" \t", substr(s, j, 1)); j--);
  if (j < first || index(";&|(\n", substr(s, j, 1))) return 1
  for (k = j; k >= first && !index(WORDEND ")", substr(s, k, 1)); k--);
  return substr(s, k + 1, j - k) in keyword
}
# A heredoc operator at i: its delimiter goes in hdw and its `<<-` in hddash; returns
# the index after the delimiter.
function heredoc(s, i) {
  i += 2; hddash = (substr(s, i, 1) == "-")
  if (hddash) i++
  while (substr(s, i, 1) == " " || substr(s, i, 1) == "\t") i++
  return hdword(s, i)
}
# From inside an opening `(` or `{` at depth d, to the closer that returns to 0. In
# a `(`, comments, `${...}`, arithmetic, heredoc bodies and the `)` ending a `case`
# pattern close nothing. Quotes close nothing in either.
function closer(s, i, d, open, shut,   n, c, k, nh, cases, first) {
  nh = cases = 0; first = i
  for (n = length(s); i <= n; i++) {
    c = substr(s, i, 1)
    if (c == "\\") i++
    else if (c == SQ) i = sqend(s, i + 1)
    else if (c == "\"" || c == BQ) i = qend(s, i + 1, c)
    else if (open != "(") { if (c == open) d++; else if (c == shut && --d == 0) return i }
    else if (c == "#" && wordstart(s, i, first)) {
      while (i < n && substr(s, i + 1, 1) != "\n") i++
    } else if (c == "$" && substr(s, i + 1, 2) == "((") i = arithend(s, i + 3)
    else if (c == "$" && substr(s, i + 1, 1) == "{") i = closer(s, i + 2, 1, "{", "}")
    else if (c == "<" && substr(s, i, 3) == "<<<") i += 2
    else if (c == "<" && substr(s, i + 1, 1) == "<") {
      i = heredoc(s, i) - 1; cdelim[++nh] = hdw; cdash[nh] = hddash
    } else if (c == "\n" && nh) {
      for (k = 1; k <= nh; k++) i = skipbody(s, i + 1, cdelim[k], cdash[k]) - 1
      nh = 0
    } else if (keywordat(s, i, "case", first)) { casedepth[++cases] = d; i += 3 }
    else if (cases && keywordat(s, i, "esac", first)) { cases--; i += 3 }
    else if (c == ")" && cases && d == casedepth[cases]) continue
    else if (c == "(") d++
    else if (c == ")" && --d == 0) return i
  }
  return n + 1
}
# Queues each command substitution in t, which arithmetic, `${...}` or an array
# literal holds.
function subs(t,   n, i, c, e, indq) {
  n = length(t)
  for (i = 1; i <= n; i++) {
    c = substr(t, i, 1)
    if (c == "\\") i++
    else if (c == "\"") indq = !indq
    else if (c == SQ && !indq) i = sqend(t, i + 1)
    else if (c == BQ) { e = qend(t, i + 1, BQ); push(unbq(substr(t, i + 1, e - i - 1))); i = e }
    else if ((c == "$" || (!indq && (c == "<" || c == ">"))) && substr(t, i + 1, 1) == "(" &&
      !(c == "$" && substr(t, i + 2, 1) == "(")) {
      e = closer(t, i + 2, 1, "(", ")"); push(substr(t, i + 2, e - i - 2)); i = e
    }
  }
}
# A backtick body, with the escapes bash removes from it.
function unbq(t,   out, i, c, d) {
  out = ""
  for (i = 1; i <= length(t); i++) {
    c = substr(t, i, 1); d = substr(t, i + 1, 1)
    if (c == "\\" && (d == "$" || d == BQ || d == "\\")) { out = out d; i++ } else out = out c
  }
  return out
}
# A `$` or backtick at i: appends its text to the word, queues any command in it,
# and returns the index after it.
function expand(s, i, indq,   c2, e, n, c) {
  if (substr(s, i, 1) == BQ) {
    e = qend(s, i + 1, BQ); push(unbq(substr(s, i + 1, e - i - 1)))
    cur = cur substr(s, i, e - i + 1); return e + 1
  }
  c2 = substr(s, i + 1, 1)
  if (c2 == "(" && substr(s, i + 2, 1) == "(") { e = arithend(s, i + 3); subs(substr(s, i + 3, e - i - 3)) }
  else if (c2 == "(") { e = closer(s, i + 2, 1, "(", ")"); push(substr(s, i + 2, e - i - 2)) }
  else if (c2 == "{") { e = closer(s, i + 2, 1, "{", "}"); subs(substr(s, i + 2, e - i - 2)) }
  else if (!indq && c2 == "\"") { quoted = 1; return dq(s, i + 2) }
  else if (!indq && c2 == SQ) {
    quoted = 1; n = length(s)
    for (i += 2; i <= n; i++) {
      c = substr(s, i, 1)
      if (c == "\\") { cur = cur substr(s, ++i, 1); continue }
      if (c == SQ) break
      cur = cur c
    }
    return i + 1
  } else if (c2 != "" && index("#?$!@*-0123456789", c2)) { cur = cur "$" c2; return i + 2 }
  else { cur = cur "$"; return i + 1 }
  cur = cur substr(s, i, e - i + 1); return e + 1
}
# Inside double quotes from i: appends the text, returns the index after the close.
function dq(s, i,   n, c, d) {
  for (n = length(s); i <= n;) {
    c = substr(s, i, 1)
    if (c == "\"") return i + 1
    if (c == "\\") {
      d = substr(s, i + 1, 1)
      if (d != "\n") cur = cur (index("$\"\\" BQ, d) ? d : c d)
      i += 2
    } else if (c == "$" || c == BQ) i = expand(s, i, 1)
    else { cur = cur c; i++ }
  }
  return i
}
# A heredoc delimiter from i, quotes removed, into hdw; returns the index after it.
function hdword(s, i,   n, c, e) {
  hdw = ""
  for (n = length(s); i <= n;) {
    c = substr(s, i, 1)
    if (index(" \t\n;&|<>()", c)) break
    if (c == "\\") { hdw = hdw substr(s, i + 1, 1); i += 2 }
    else if (c == SQ) { e = sqend(s, i + 1); hdw = hdw substr(s, i + 1, e - i - 1); i = e + 1 }
    else if (c == "\"") { e = qend(s, i + 1, "\""); hdw = hdw substr(s, i + 1, e - i - 1); i = e + 1 }
    else { hdw = hdw c; i++ }
  }
  return i
}
# Skips a heredoc body starting at line i; returns the index after its delimiter line.
function skipbody(s, i, delim, dash,   n, j, line) {
  for (n = length(s); i <= n;) {
    j = index(substr(s, i), "\n")
    if (j == 0) return n + 1
    line = substr(s, i, j - 1); i += j
    if (dash) sub(/^\t+/, "", line)
    if (line == delim) return i
  }
  return i
}
function lex(s,   n, i, c, d, e, nh, k) {
  nt = 0; cur = ""; inw = 0; quoted = 0; nh = 0; n = length(s)
  for (i = 1; i <= n;) {
    c = substr(s, i, 1); d = substr(s, i + 1, 1)
    if (c == " " || c == "\t") { flush(); i++ }
    else if (c == "\n") {
      flush(); addtok("S", c); i++
      for (k = 1; k <= nh; k++) i = skipbody(s, i, hdelim[k], hdash[k])
      nh = 0
    } else if (c == "#" && !inw) { while (i <= n && substr(s, i, 1) != "\n") i++ }
    else if (c == "\\") { if (d != "\n") { cur = cur d; inw = 1; quoted = 1 }; i += 2 }
    else if (c == SQ) {
      e = sqend(s, i + 1); cur = cur substr(s, i + 1, e - i - 1); inw = 1; quoted = 1; i = e + 1
    } else if (c == "\"") { inw = 1; quoted = 1; i = dq(s, i + 1) }
    else if (c == "$" || c == BQ) { inw = 1; i = expand(s, i, 0) }
    else if ((c == "<" || c == ">") && d == "(") {
      flush(); e = closer(s, i + 2, 1, "(", ")"); push(substr(s, i + 2, e - i - 2))
      cur = substr(s, i, e - i + 1); inw = 1; i = e + 1
    } else if (c == "<" || c == ">" || (c == "&" && d == ">")) {
      if (inw && !quoted && cur ~ /^([0-9]+|\{[A-Za-z_][A-Za-z0-9_]*\})$/) { cur = ""; inw = 0 }
      flush()
      if (c == "<" && d == "<" && substr(s, i + 2, 1) == "<") { addtok("R", "<<<"); i += 3 }
      else if (c == "<" && d == "<") { i = heredoc(s, i); hdelim[++nh] = hdw; hdash[nh] = hddash }
      else {
        i += (c == "&") ? 2 : 1; d = substr(s, i, 1)
        if (d == ">" || d == "&" || d == "|" || (c == "<" && d == ">")) i++
        addtok("R", c)
      }
    } else if (c == ";" || c == "&" || c == "|") {
      flush(); addtok("S", c); i++
      if (d == c || d == "&") i++
    } else if (c == "(" && inw && cur ~ /=$/) {
      e = closer(s, i + 1, 1, "(", ")"); subs(substr(s, i + 1, e - i - 1))
      cur = cur substr(s, i, e - i + 1); i = e + 1
    } else if (c == "(" && !inw && d == "(") {
      e = arithend(s, i + 2); subs(substr(s, i + 2, e - i - 2))
      cur = substr(s, i, e - i + 1); inw = 1; i = e + 1
    } else if (c == "(" || c == ")") { flush(); addtok("S", c); i++ }
    else { cur = cur c; inw = 1; i++ }
  }
  flush()
}
# Skips the options of a wrapper, and what it takes before its command; returns the
# index of its command word.
function wrapper(base, p, m,   w, v) {
  for (; p <= m; p++) {
    w = words[p]
    if (w == "--") { p++; break }
    if (w !~ /^-./) break
    if (base == "command" && w ~ /[vV]/) return m + 1
    if (base == "env" && w ~ /^(-S|--split-string)/) {
      v = w; sub(/^(-S|--split-string=?)/, "", v); push(v == "" ? words[p + 1] : v)
    }
    if (index(wrapper_options[base], " " w " ")) p++
  }
  if (base == "timeout") p++
  if (base == "env" || base == "sudo") while (p <= m && words[p] ~ ASSIGN) p++
  return p
}
# The refused `cargo <subcommand>` of a cargo command, or "" when it is allowed.
function cargo(p, m,   k, w) {
  for (k = p; k <= m && words[k] != "--"; k++) {
    w = words[k]; sub(/=.*/, "", w)
    if (w in info) return ""
  }
  if (p <= m && words[p] ~ /^\+/) p++
  for (; p <= m && words[p] ~ /^-/; p++) if (words[p] in cvalued) p++
  if (p > m || words[p] in exempt) return ""
  return "cargo " words[p]
}
function shell(p, m,   w, c) {
  for (c = 0; p <= m; p++) {
    w = words[p]
    if (w == "--" || w == "-") { p++; break }
    if (w !~ /^[-+]./) break
    if (w ~ /^-[A-Za-z]*c[A-Za-z]*$/) c = 1
    else if (w ~ /^[-+][oO]$/ || w == "--rcfile" || w == "--init-file") p++
  }
  if (c && p <= m) push(words[p])
  return ""
}
# "nested" when the words after a scripts/heavy or scripts/detached run scripts/heavy. An
# `env -S` string there is under the launcher, so what wrapper() queues is dropped.
function nested(p, m,   w, base, queued) {
  while (p <= m) {
    w = words[p]; base = w; sub(/.*\//, "", base)
    if (w ~ /(^|\/)scripts\/heavy$/) return "nested"
    if (w ~ /^--(follow|setenv=)/ || w ~ ASSIGN) p++
    else if (base in wrapper_options) { queued = nq; p = wrapper(base, p + 1, m); nq = queued }
    else return ""
  }
  return ""
}
function command(m,   p, w, base) {
  for (p = 1; p <= m && (words[p] in keyword || words[p] ~ ASSIGN); p++);
  while (p <= m) {
    w = words[p]; base = w; sub(/.*\//, "", base)
    if (w ~ /(^|\/)scripts\/(heavy|detached)$/) return nested(p + 1, m)
    if (base == "cargo") return cargo(p + 1, m)
    if (base == "sh" || base == "bash") return shell(p + 1, m)
    if (!(base in wrapper_options)) return ""
    p = wrapper(base, p + 1, m)
  }
  return ""
}
function scan(s,   k, m, r) {
  lex(s)
  m = 0
  for (k = 1; k <= nt; k++) {
    if (tt[k] == "S") { r = command(m); if (r != "") return r; m = 0 }
    else if (tt[k] == "R") { if (k < nt && tt[k + 1] == "W") k++ }
    else words[++m] = tv[k]
  }
  return command(m)
}
function set(arr, list,   a, i, n) { n = split(list, a, " "); for (i = 1; i <= n; i++) arr[a[i]] = 1 }
BEGIN {
  SQ = sprintf("%c", 39); BQ = "`"
  # The characters before which a word starts.
  WORDEND = " \t\n;&|("
  ASSIGN = "^[A-Za-z_][A-Za-z0-9_]*(\\[[^]]*\\])?\\+?="
  set(exempt, "fmt update metadata tree version help search locate-project pkgid generate-lockfile fetch verify-project clean install")
  set(cvalued, "-C --manifest-path --config --color -Z")
  set(info, "-V --version -h --help --list --explain")
  set(keyword, "! { } if then elif else fi while until do done esac")
  # Each wrapper, with its options that take the next word as their value.
  wrapper_options["env"] = " -u --unset -C --chdir -S --split-string "
  wrapper_options["timeout"] = " -s --signal -k --kill-after "
  wrapper_options["nice"] = " -n --adjustment "
  wrapper_options["stdbuf"] = " -i -o -e --input --output --error "
  wrapper_options["time"] = " -f --format -o --output "
  wrapper_options["command"] = " "
  wrapper_options["exec"] = " -a "
  wrapper_options["sudo"] = " -u --user -g --group -C --close-from -D --chdir -h --host -p --prompt -r --role -t --type -U --other-user -T --command-timeout "
  wrapper_options["xargs"] = " -a --arg-file -d --delimiter -E -I -L --max-lines -n --max-args -P --max-procs -s --max-chars --process-slot-var "
  wrapper_options["systemd-run"] = " -p --property -E --setenv -u --unit -H --host -M --machine --description --slice --uid --gid --nice --working-directory --service-type "
  wrapper_options["nohup"] = " "
  # A heavy at any other path than scripts/heavy is read through, not trusted.
  wrapper_options["heavy"] = " "
}
{ src = (NR == 1) ? $0 : src "\n" $0 }
END {
  push(src)
  for (q = 1; q <= nq; q++) { r = scan(queue[q]); if (r != "") { print r; exit } }
}') || exit 0
[[ -n $refused ]] || exit 0
if [[ $refused == nested ]]; then
  reason="Drop the inner scripts/heavy: scripts/detached already runs its command through scripts/heavy, and one inside another runs nothing: it fails on a scope name in use, or waits for the lock the outer one holds. For example \`scripts/detached cargo test --locked --features tabletop --no-run\` (docs/agents/parallel-work.md, \"Detached local checks\")."
else
  reason="Run Cargo through scripts/heavy from the checkout it is for, for example \`scripts/heavy cargo test --locked --test integration seat_brief::\`. It takes the shared build lock, opens a memory scope and sets the worktree's private target (docs/agents/parallel-work.md, \"Builds\"). Refused: ${refused}."
fi
jq -n --arg r "$reason" \
  '{hookSpecificOutput: {hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: $r}}'
exit 0
