import FoldoutExtract.Emit

/-! Command line. Adapted from `DepGraph.lean` of the Riemann Proof Atlas
(Copyright (c) 2026 Ahmad Hassanat, MIT, see `LICENSE-ATLAS`). -/

open Lean

namespace FoldoutExtract

def usage : String := "\
usage: lake env foldout-extract --import MODULE... --project PREFIX... --root NAME... --out FILE

  --import MODULE   module to load, repeatable
  --project PREFIX  module prefix of the proof, repeatable; the rest is an external leaf
  --root NAME       main theorem, repeatable
  --out FILE        JSON lines, see docs/format.md

Run it from the Lake workspace that contains the compiled proof. The statements are compared with
every library compiled there, loaded or not."

structure Args where
  imports  : Array String := #[]
  projects : Array String := #[]
  roots    : Array String := #[]
  out      : Option String := none
  help     : Bool := false

partial def parseArgs : List String → Args → Except String Args
  | [], a => return a
  | "--help" :: _, a | "-h" :: _, a => return { a with help := true }
  | flag :: rest, a => do
    let value : Except String (String × List String) := match rest with
      | v :: rest => if v.startsWith "--" then throw s!"{flag} needs a value" else return (v, rest)
      | [] => throw s!"{flag} needs a value"
    match flag with
    | "--import"  => let (v, rest) ← value; parseArgs rest { a with imports := a.imports.push v }
    | "--project" => let (v, rest) ← value; parseArgs rest { a with projects := a.projects.push v }
    | "--root"    => let (v, rest) ← value; parseArgs rest { a with roots := a.roots.push v }
    | "--out"     => let (v, rest) ← value; parseArgs rest { a with out := some v }
    | _ => throw s!"unknown argument '{flag}'"

/-- `String.toName` refuses the number in `_private.M.0.foo`. -/
def parseName (s : String) : Name :=
  match s.toName with
  | .anonymous => s.splitOn "." |>.foldl (init := .anonymous) fun n c =>
      match c.toNat? with
      | some i => .num n i
      | none => .str n c
  | n => n

/-- Names that may be what the user meant: same last component. -/
def suggestions (env : Environment) (root : Name) : List String :=
  let last := root.componentsRev.head?
  let found := env.constants.fold (init := #[]) fun acc n _ =>
    if n.componentsRev.head? == last && !isAux n then acc.push n.toString else acc
  (found.qsort fun a b => a.length < b.length || (a.length == b.length && a < b)).toList.take 5

def checkRoots (p : Project) (roots : Array Name) : IO Unit := do
  for r in roots do
    unless p.env.contains r do
      let s := suggestions p.env r
      let hint := if s.isEmpty then "" else s!"\n  similar names: {", ".intercalate s}"
      throw <| IO.userError s!"unknown root '{r}': no such declaration in the loaded modules{hint}"
    unless p.owns r do
      throw <| IO.userError
        s!"root '{r}' is in module '{p.moduleOf r}', which matches no --project prefix"

def log (s : String) : IO Unit := do
  let e ← IO.getStderr
  e.putStrLn s
  e.flush

def headerLine (args : Args) (env : Environment) (roots : Array Name) : IO String := do
  let axioms ← roots.mapM fun r => do
    let axs ← runCore env .anonymous (collectAxioms r)
    return s!"{quote r.toString}:{strings (axs.map (·.toString) |>.qsort (· < ·))}"
  return s!"\{\"foldout\":1,\"lean\":{quote Lean.versionString}" ++
    field "imports" (strings args.imports) ++ field "project" (strings args.projects) ++
    field "roots" (strings (roots.map (·.toString))) ++
    field "axioms" ("{" ++ ",".intercalate axioms.toList ++ "}") ++ "}"

def report (stats : Stats) : IO Unit := do
  let list (what : String) (ns : Array Name) := do
    unless ns.isEmpty do
      let shown := ", ".intercalate <| (ns.toList.take 5).map (·.toString)
      log s!"warning: {what}: {ns.size} ({shown}{if ns.size > 5 then ", …" else ""})"
  list "printed without notations, the printer failed" stats.raw
  list "text incomplete, step limit reached" stats.cut
  list "formulas with the same text not compared" stats.unsure
  list "hidden arguments and operations not looked for" stats.unread
  list "body left out, too long to print" stats.noValue
  list "no statement tree" (stats.noTree.map (·.1))
  if let some (_, e) := stats.noTree[0]? then log s!"  first error: {e}"

def extract (args : Args) (h : IO.FS.Handle) : IO Unit := do
  let t0 ← IO.monoMsNow
  let secs := do return s!"{((← IO.monoMsNow) - t0) / 1000} s"
  let sysroot ← try findSysroot catch _ =>
    throw <| IO.userError "cannot find Lean: run this command through 'lake env'"
  initSearchPath sysroot
  -- The default level, `private`, loads proof terms and private data whatever the module exports.
  unsafe enableInitializersExecution
  let env ← importModules (args.imports.map fun m => { module := parseName m }) {}
    (trustLevel := 1024) (leakEnv := true) (loadExts := true)
  log s!"loaded {env.header.moduleNames.size} modules, {← secs}"
  let project : Project := { env, prefixes := args.projects.toList.map parseName }
  let roots := args.roots.map parseName
  checkRoots project roots
  let vs ← IO.ofExcept (walk project roots.toList)
  let inner := vs.filter (!·.ext)
  let edges := inner.foldl (· + ·.refs.size) 0
  log s!"{inner.size} project declarations, {vs.size - inner.size} external leaves, \
    {edges} edges, {← secs}"
  let (hashes, wanted, twins) := hashesAndTwins project vs
  let others ← otherModules project
  let (twins, failed) ← twinsInFiles project wanted twins others
  log s!"{twins.size} library twins, {others.size} modules read besides the loaded ones, {← secs}"
  if let some (m, e) := failed[0]? then
    log s!"warning: modules not compared: {failed.size}, the first one is {m}: {e}"
  h.putStrLn (← headerLine args env roots)
  let e ← Emitter.new project
  for v in vs do
    h.putStrLn (← e.line v hashes[v.name]? twins[v.name]?)
  h.flush
  report (← e.stats.get)
  log s!"done, {← secs}"

def run (argv : List String) : IO UInt32 := do
  let args ← match parseArgs argv {} with
    | .ok a => pure a
    | .error e => log s!"error: {e}\n\n{usage}"; return 2
  if args.help then
    IO.println usage
    return 0
  for (missing, flag) in [(args.imports.isEmpty, "--import"), (args.projects.isEmpty, "--project"),
      (args.roots.isEmpty, "--root"), (args.out.isNone, "--out")] do
    if missing then
      log s!"error: {flag} is required\n\n{usage}"
      return 2
  let out : System.FilePath := args.out.getD ""
  if ← out.isDir then
    log s!"error: cannot write '{out}': it is a directory"
    return 1
  -- Opened before the slow import. Renamed at the end: a failed run leaves no half-written file.
  let part := out.addExtension "part"
  let h ← try IO.FS.Handle.mk part .write catch e =>
    log s!"error: cannot write '{out}': {e}"
    return 1
  try
    extract args h
    IO.FS.rename part out
    return 0
  catch e =>
    log s!"error: {e}"
    IO.FS.removeFile part
    return 1

end FoldoutExtract

def main (args : List String) : IO UInt32 :=
  FoldoutExtract.run args
