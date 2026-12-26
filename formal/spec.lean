






set_option linter.unusedSimpArgs false


def escChar (c : Char) : List Char :=
  if c = '<' then ['&', 'l', 't', ';']
  else if c = '>' then ['&', 'g', 't', ';']
  else if c = '&' then ['&', 'a', 'm', 'p', ';']
  else if c = '"' then ['&', 'q', 'u', 'o', 't', ';']
  else if c = '\'' then ['&', '#', '3', '9', ';']
  else [c]

def esc (s : List Char) : List Char :=
  s.flatMap escChar

def slugChar (c : Char) : Bool :=
  (97 <= c.toNat && c.toNat <= 122) ||
  (48 <= c.toNat && c.toNat <= 57) ||
  (c == '-')

def validSlug (s : List Char) : Bool :=
  match s with
  | [] => false
  | c :: _ => (slugChar c && !(c == '-')) && s.all slugChar

def startsSlashSlash : List Char → Bool
  | '/' :: '/' :: _ => true
  | _ => false

def hasBadChar (u : List Char) : Bool :=
  u.any fun c => (c == '\\') || decide (c.toNat ≤ 32) || (c.toNat == 127)

def startsHttps : List Char → Bool
  | 'h' :: 't' :: 't' :: 'p' :: 's' :: ':' :: '/' :: '/' :: _ => true
  | _ => false

def hostOf (u : List Char) : List Char :=
  (u.drop 8).takeWhile (· != '/')

def uniWhitespace (c : Char) : Bool :=
  c.isWhitespace || [133, 160, 5760, 8192, 8193, 8194, 8195, 8196, 8197, 8198, 8199, 8200, 8201, 8202, 8232, 8233, 8239, 8287, 12288].contains c.toNat

def asciiAlnumDash (c : Char) : Bool :=
  decide ((48 ≤ c.toNat ∧ c.toNat ≤ 57) ∨ (65 ≤ c.toNat ∧ c.toNat ≤ 90)
    ∨ (97 ≤ c.toNat ∧ c.toNat ≤ 122) ∨ c = '-')

def labelOk (l : List Char) : Bool :=
  !(l.isEmpty) && decide (l.length ≤ 63) && l.all asciiAlnumDash
    && !(l.head? == some '-') && !(l.getLast? == some '-')

def splitOnDot : List Char → List (List Char)
  | [] => [[]]
  | '.' :: t => [] :: splitOnDot t
  | c :: t =>
    match splitOnDot t with
    | [] => [[c]]
    | h :: tl => (c :: h) :: tl

def portValue (p : List Char) : Nat :=
  p.foldl (fun acc c => acc * 10 + (c.toNat - 48)) 0

def portOk (rest : List Char) : Bool :=
  match rest with
  | [] => true
  | _ :: port =>
    !(port.isEmpty) && port.all (fun c => decide (48 ≤ c.toNat ∧ c.toNat ≤ 57))
      && decide (portValue port ≤ 65535)

def hostportOk (hostport : List Char) : Bool :=
  portOk (hostport.dropWhile (· != ':'))
    && (splitOnDot (hostport.takeWhile (· != ':'))).all labelOk

def httpsOk (u : List Char) : Bool :=
  let host := hostOf u
  !(host.isEmpty) && !(host.contains '@') && hostportOk host

def fragOk (u : List Char) : Bool :=
  match u.dropWhile (· != '#') with
  | [] => true
  | _ :: frag => frag.all fun c => c.isAlphanum || (c == '-') || (c == '_')

def pathOf (u : List Char) : List Char :=
  u.takeWhile (· != '#')

def stripHtmlSuffix (p : List Char) : Option (List Char) :=
  match p.reverse with
  | 'l' :: 'm' :: 't' :: 'h' :: '.' :: rev => some rev.reverse
  | _ => none

def slugHtml (p : List Char) : Bool :=
  match stripHtmlSuffix p with
  | some s => validSlug s
  | none => false

def relOk (u : List Char) : Bool :=
  let p := pathOf u
  (p == "index.html".toList) || (p == "./index.html".toList) || (p == "../index.html".toList)
    || slugHtml p
    || (match p with | 'a' :: '/' :: rest => slugHtml rest | _ => false)
    || (match p with | '.' :: '/' :: 'a' :: '/' :: rest => slugHtml rest | _ => false)
    || (match p with | '.' :: '.' :: '/' :: 'a' :: '/' :: rest => slugHtml rest | _ => false)

def urlOk (u : List Char) : Bool :=
  if startsSlashSlash u then false
  else if hasBadChar u then false
  else if startsHttps u then httpsOk u
  else relOk u && fragOk u

theorem escChar_safe (c : Char) (x : Char) (hx : x ∈ escChar c) :
    x ≠ '<' ∧ x ≠ '>' ∧ x ≠ '"' ∧ x ≠ '\'' := by
  unfold escChar at hx
  by_cases h1 : c = '<'
  · simp [h1] at hx
    rcases hx with rfl | rfl | rfl | rfl <;> decide
  by_cases h2 : c = '>'
  · simp [h1, h2] at hx
    rcases hx with rfl | rfl | rfl | rfl <;> decide
  by_cases h3 : c = '"'
  · simp [h1, h2, h3] at hx
    rcases hx with rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  by_cases h4 : c = '\''
  · simp [h1, h2, h3, h4] at hx
    rcases hx with rfl | rfl | rfl | rfl | rfl <;> decide
  by_cases h5 : c = '&'
  · simp [h1, h2, h3, h4, h5] at hx
    rcases hx with rfl | rfl | rfl | rfl | rfl <;> decide
  · simp [h1, h2, h3, h4, h5] at hx
    subst hx
    exact ⟨h1, h2, h3, h4⟩

theorem esc_safe (s : List Char) (x : Char) (hx : x ∈ esc s) :
    x ≠ '<' ∧ x ≠ '>' ∧ x ≠ '"' ∧ x ≠ '\'' := by
  unfold esc at hx
  rw [List.mem_flatMap] at hx
  obtain ⟨c, _, hc⟩ := hx
  exact escChar_safe c x hc


theorem urlOk_slashslash (rest : List Char) :
    urlOk ('/' :: '/' :: rest) = false := by
  unfold urlOk startsSlashSlash
  simp

theorem urlOk_bad_char (u : List Char) (c : Char) (hc : c ∈ u)
    (hbad : c == '\\' ∨ c.toNat ≤ 32 ∨ c.toNat == 127) :
    urlOk u = false := by
  have hb : hasBadChar u = true := by
    unfold hasBadChar
    rw [List.any_eq_true]
    exact ⟨c, hc, by rcases hbad with h | h | h <;> simp [h]⟩
  by_cases hs : startsSlashSlash u = true
  · simp [urlOk, hs]
  · simp [urlOk, hs, hb]

theorem urlOk_https_host_no_at (u : List Char) (hs : startsHttps u = true)
    (h : urlOk u = true) :
    '@' ∉ hostOf u := by
  by_cases hsl : startsSlashSlash u = true
  · simp [urlOk, hsl] at h
  by_cases hb : hasBadChar u = true
  · simp [urlOk, hsl, hb] at h
  · simp [urlOk, hsl, hb, hs, httpsOk] at h
    have h2 := h.1.2
    exact h2


theorem validSlug_chars (s : List Char) (h : validSlug s = true) :
    s.all slugChar = true := by
  cases s with
  | nil => simp [validSlug] at h
  | cons c t =>
    simp only [validSlug, Bool.and_eq_true] at h
    exact h.2

def initSegs : List String → List String
  | [] => []
  | [_] => []
  | x :: y :: ys => x :: initSegs (y :: ys)

def popSeg : List String → Option (List String)
  | [] => none
  | xs => some (initSegs xs)

def resolveStep (acc : List String) (seg : String) : Option (List String) :=
  if seg = "" ∨ seg = "." then some acc
  else if seg = ".." then popSeg acc
  else some (acc ++ [seg])

def resolveSegs : List String → List String → Option (List String)
  | acc, [] => some acc
  | acc, seg :: rest =>
    match resolveStep acc seg with
    | none => none
    | some acc' => resolveSegs acc' rest

def pageDirSegs (page : String) : List String :=
  initSegs (page.splitOn "/")

def resolvePath (page href : String) : Option String :=
  match resolveSegs (pageDirSegs page) (href.splitOn "/") with
  | some [] => none
  | some segs => some ("/".intercalate segs)
  | none => none

theorem initSegs_no_dotdot (xs : List String) (h : ".." ∉ xs) : ".." ∉ initSegs xs := by
  induction xs with
  | nil => simp [initSegs]
  | cons x xs ih =>
    cases xs with
    | nil => simp [initSegs]
    | cons y ys =>
      have hx : x ≠ ".." := fun hh => h (by simp [hh])
      have htail : ".." ∉ (y :: ys) := fun hm => h (List.mem_cons_of_mem x hm)
      have ih' := ih htail
      simp only [initSegs]
      intro hmem
      simp only [List.mem_cons] at hmem
      rcases hmem with rfl | h2
      · exact hx rfl
      · exact ih' h2

theorem resolveSegs_no_dotdot (segs acc : List String) (hacc : ".." ∉ acc) :
    (∀ r, resolveSegs acc segs = some r → ".." ∉ r) := by
  induction segs generalizing acc with
  | nil =>
    intro r hr
    simp [resolveSegs] at hr
    subst hr
    exact hacc
  | cons seg rest ih =>
    intro r hr
    cases hstep : resolveStep acc seg with
    | none =>
      rw [resolveSegs, hstep] at hr
      simp at hr
    | some acc' =>
      have hacc' : ".." ∉ acc' := by
        by_cases h1 : seg = "" ∨ seg = "."
        · have : acc' = acc := by
            have h2 := hstep
            simp [resolveStep, h1] at h2
            exact h2.symm
          subst this
          exact hacc
        · have h1a : seg ≠ "" := fun hh => h1 (Or.inl hh)
          have h1b : seg ≠ "." := fun hh => h1 (Or.inr hh)
          by_cases h2seg : seg = ".."
          · cases acc with
            | nil =>
              exfalso
              simp [resolveStep, h1a, h1b, h2seg, popSeg] at hstep
            | cons a acc0 =>
              have heq : acc' = initSegs (a :: acc0) := by
                have h2 := hstep
                simp [resolveStep, h1a, h1b, h2seg, popSeg] at h2
                exact h2.symm
              subst heq
              exact initSegs_no_dotdot _ hacc
          · have heq : acc' = acc ++ [seg] := by
              have h2 := hstep
              simp [resolveStep, h1a, h1b, h2seg] at h2
              exact h2.symm
            subst heq
            intro hm
            rw [List.mem_append] at hm
            rcases hm with hm | hm
            · exact hacc hm
            · simp only [List.mem_singleton] at hm
              subst hm
              exact h2seg rfl
      have hr' : resolveSegs acc' rest = some r := by
        rw [resolveSegs, hstep] at hr
        exact hr
      exact ih acc' hacc' r hr'

theorem resolvePath_sound (page href : String) (hpage : ".." ∉ pageDirSegs page) :
    ∃ segs : List String, ".." ∉ segs ∧
      resolvePath page href =
        (match segs with
        | [] => none
        | _ => some ("/".intercalate segs)) := by
  unfold resolvePath
  cases hs : resolveSegs (pageDirSegs page) (href.splitOn "/") with
  | none => exact ⟨[], by simp, by simp [hs]⟩
  | some segs =>
    refine ⟨segs, resolveSegs_no_dotdot _ _ hpage segs hs, ?_⟩
    cases segs with
    | nil => simp [hs]
    | cons a rest => simp [hs]

theorem witnesses_nonvacuous :
    validSlug "a".toList = true ∧ validSlug "-a".toList = false
      ∧ urlOk "index.html".toList = true ∧ urlOk "//evil.example".toList = false
      ∧ urlOk "https://example.com".toList = true
      ∧ urlOk "https://user@evil.example".toList = false
      ∧ escChar '<' = ['&', 'l', 't', ';'] ∧ escChar 'x' = ['x'] := by
  decide





def rleDecode : Nat → List Nat → List Nat
  | 0, _ => []
  | _ + 1, [] => []
  | fuel + 1, h :: rest =>
      if h == 0 then rleDecode fuel rest
      else if h < 128 then (rest.take h) ++ rleDecode fuel (rest.drop h)
      else
        match rest with
        | [] => []
        | v :: rest' => List.replicate (h - 127) v ++ rleDecode fuel rest'

def rleEncodeBlock (chunk : List Nat) : List Nat :=
  match chunk with
  | [] => []
  | x :: _ =>
      if (chunk.all (· == x) ∧ 3 ≤ chunk.length) then
        (127 + chunk.length) :: [x]
      else
        chunk.length :: chunk

def rleEncodeFuel : Nat → List Nat → List Nat
  | 0, _ => []
  | _ + 1, [] => []
  | fuel + 1, xs =>
      rleEncodeBlock (xs.take 127) ++ rleEncodeFuel fuel (xs.drop 127)

def rleEncode (xs : List Nat) : List Nat :=
  rleEncodeFuel xs.length xs

theorem rleDecode_run (n x : Nat) (h3 : 3 ≤ n) (h127 : n ≤ 127) :
    rleDecode 2 [127 + n, x] = List.replicate n x := by
  have h1 : ¬((127 + n) == 0) := by simp only [beq_iff_eq]; omega
  have h2 : ¬(127 + n < 128) := by omega
  unfold rleDecode
  dsimp only
  rw [ite_eq_right h1, ite_eq_right h2, show rleDecode 1 ([] : List Nat) = [] from rfl,
    show 127 + n - 127 = n by omega]
  exact List.append_nil _

theorem rleDecode_literal (chunk : List Nat) (hpos : 0 < chunk.length)
    (hle : chunk.length ≤ 127) :
    rleDecode 2 (chunk.length :: chunk) = chunk := by
  have h1 : ¬(chunk.length == 0) := by simp only [beq_iff_eq]; omega
  have h2 : chunk.length < 128 := by omega
  simp only [rleDecode, ite_eq_right h1, ite_eq_left h2]
  rw [List.take_of_length_le (Nat.le_refl _), List.drop_of_length_le (Nat.le_refl _),
    show rleDecode 1 ([] : List Nat) = [] from rfl]
  simp

theorem all_eq_replicate (xs : List Nat) (x : Nat) (h : xs.all (· == x) = true) :
    xs = List.replicate xs.length x := by
  induction xs with
  | nil => rfl
  | cons y ys ih =>
    simp only [List.all_cons, Bool.and_eq_true, beq_iff_eq] at h
    rw [ih h.2, h.1]
    simp only [List.length_cons, List.replicate_succ, List.length_replicate]

theorem rleEncodeBlock_decode (chunk : List Nat) (hpos : 0 < chunk.length)
    (hle : chunk.length ≤ 127) :
    rleDecode 2 (rleEncodeBlock chunk) = chunk := by
  cases chunk with
  | nil => simp at hpos
  | cons x xs =>
    by_cases hall : ((x :: xs).all (· == x) ∧ 3 ≤ (x :: xs).length)
    · have hblock : rleEncodeBlock (x :: xs) = (127 + (x :: xs).length) :: [x] := by
        simp only [rleEncodeBlock, ite_eq_left hall]
      rw [hblock]
      have hrep : (x :: xs) = List.replicate (x :: xs).length x :=
        all_eq_replicate (x :: xs) x (by exact hall.1)
      rw [rleDecode_run _ x hall.2 hle, hrep, List.length_replicate]
    · have hblock : rleEncodeBlock (x :: xs) = (x :: xs).length :: (x :: xs) := by
        simp only [rleEncodeBlock, ite_eq_right hall]
      rw [hblock]
      exact rleDecode_literal (x :: xs) hpos hle

theorem rleDecode_append_block (fuel : Nat) (chunk rest : List Nat)
    (hpos : 0 < chunk.length) (hle : chunk.length ≤ 127) :
    rleDecode (fuel + 1) (rleEncodeBlock chunk ++ rest) =
      chunk ++ rleDecode fuel rest := by
  cases chunk with
  | nil => simp at hpos
  | cons x xs =>
    by_cases hall : ((x :: xs).all (· == x) ∧ 3 ≤ (x :: xs).length)
    · have hblock : rleEncodeBlock (x :: xs) = (127 + (x :: xs).length) :: [x] := by
        simp only [rleEncodeBlock, ite_eq_left hall]
      have hrep : (x :: xs) = List.replicate (x :: xs).length x :=
        all_eq_replicate (x :: xs) x hall.1
      have h1 : ¬((127 + (x :: xs).length) == 0) := by simp only [beq_iff_eq]; omega
      have h2 : ¬(127 + (x :: xs).length < 128) := by omega
      rw [hblock]
      simp only [List.cons_append, rleDecode, ite_eq_right h1, ite_eq_right h2]
      rw [show 127 + (x :: xs).length - 127 = (x :: xs).length by omega, ← hrep]
      simp only [List.nil_append, List.cons_append]
    · have hblock : rleEncodeBlock (x :: xs) = (x :: xs).length :: (x :: xs) := by
        simp only [rleEncodeBlock, ite_eq_right hall]
      have h1 : ¬((x :: xs).length == 0) := by simp only [beq_iff_eq]; omega
      have h2 : (x :: xs).length < 128 := by omega
      rw [hblock]
      simp only [List.cons_append, rleDecode, ite_eq_right h1, ite_eq_left h2]
      simp [List.take_append_of_le_length, List.drop_append_of_le_length]

theorem rle_roundtrip_fuel : ∀ (fuel : Nat) (xs : List Nat),
    xs.length ≤ fuel * 127 → rleDecode fuel (rleEncodeFuel fuel xs) = xs := by
  intro fuel
  induction fuel with
  | zero =>
    intro xs hlen
    simp at hlen
    subst hlen
    rfl
  | succ fuel ih =>
    intro xs hlen
    cases xs with
    | nil => rfl
    | cons x xs =>
      have hchunk_pos : 0 < ((x :: xs).take 127).length := by
        simp [List.length_take]
      have hchunk_le : ((x :: xs).take 127).length ≤ 127 := by
        simp only [List.length_take]
        omega
      have hdrop : ((x :: xs).drop 127).length ≤ fuel * 127 := by
        simp only [List.length_drop, List.length_take]
        omega
      unfold rleEncodeFuel
      rw [rleDecode_append_block fuel ((x :: xs).take 127) _ hchunk_pos hchunk_le,
        ih _ hdrop]
      have hsplit : ((x :: xs).take 127) ++ ((x :: xs).drop 127) = (x :: xs) :=
        List.take_append_drop 127 (x :: xs)
      exact hsplit

theorem rle_roundtrip (xs : List Nat) :
    rleDecode xs.length (rleEncode xs) = xs := by
  unfold rleEncode
  apply rle_roundtrip_fuel
  cases xs with
  | nil => simp
  | cons y ys =>
    simp only [List.length_cons]
    omega

def toStr (s : List Char) : String :=
  (s.map Char.toString).foldl (· ++ ·) ""

def escCases : List String :=
  [ "<script>alert(1)</script>"
  , "a & b \"quoted\" 'single'"
  , "plain text 123"
  , "<a href=\"x\">'&" ]

def slugCases : List String :=
  [ "sample", "a-1", "Bad_Name", "-x", "abc-DEF", "ok-slug-2" ]

def urlCases : List String :=
  [ "//evil.example/x.html", "https://user@evil.example/", "https://example.com/page"
  , "javascript:alert(1)", "http://x.example/", "index.html", "./index.html"
  , "../index.html", "other.html", "a/other.html", "../a/other.html"
  , "a/a/other.html", "https://exa mple.com/", "a/Bad_Name.html"
  , "other.html#section-1", "other.html#bad frag", "https://", "a\\b.html"
  , "other.html#", "https://example.com" ]

def genExact : Nat → List String
  | 0 => [""]
  | n + 1 => (genExact n).flatMap fun s => ['a', '1', '.', '/', '-'].map fun c => s ++ c.toString

def genUpTo (n : Nat) : List String :=
  (List.range (n + 1)).flatMap genExact

def asciiUrl (n : Nat) : String :=
  "https://a" ++ (Char.ofNat n).toString ++ "b.com/"

def vectorsText : String :=
  let escLines := escCases.map fun s =>
    "esc|" ++ s ++ "|" ++ toStr (esc s.toList)
  let slugLines := slugCases.map fun s =>
    "slug|" ++ s ++ "|" ++ toString (validSlug s.toList)
  let urlLines := urlCases.map fun s =>
    "url|" ++ s ++ "|" ++ toString (urlOk s.toList)
  let urlCpLines := (List.range 128).map fun n =>
    "urlcp|" ++ toString n ++ "|" ++ toString (urlOk (asciiUrl n).toList)
  let nbspUrl := asciiUrl 160
  let nbspLine := "url|" ++ nbspUrl ++ "|" ++ toString (urlOk nbspUrl.toList)
  let resPages : List String := ["index.html", "a/sample.html", "a/b/c.html"]
  let resLines := resPages.flatMap fun page =>
    (genUpTo 5).map fun href =>
      "res|" ++ page ++ "|" ++ href ++ "|" ++
        (match resolvePath page href with
        | none => "@@none@@"
        | some r => r)
  String.intercalate "\n" (escLines ++ slugLines ++ urlLines ++ urlCpLines ++ [nbspLine] ++ resLines) ++ "\n"

def main : IO Unit := do
  IO.FS.writeFile "formal/vectors.txt" vectorsText
  IO.println "vectors written"

/--
info: 'escChar_safe' depends on axioms: [propext]
-/
#guard_msgs in
#print axioms escChar_safe

/--
info: 'esc_safe' depends on axioms: [propext, Quot.sound]
-/
#guard_msgs in
#print axioms esc_safe

/--
info: 'urlOk_slashslash' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms urlOk_slashslash

/--
info: 'urlOk_bad_char' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms urlOk_bad_char

/--
info: 'urlOk_https_host_no_at' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms urlOk_https_host_no_at

/--
info: 'validSlug_chars' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms validSlug_chars

/--
info: 'witnesses_nonvacuous' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms witnesses_nonvacuous

/--
info: 'rle_roundtrip' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms rle_roundtrip

/--
info: 'resolveSegs_no_dotdot' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms resolveSegs_no_dotdot

/--
info: 'resolvePath_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms resolvePath_sound

inductive Tok where
  | openTag (tag : String) (attrs : List String)
  | closeTag (tag : String)
  | text
  | comment
deriving DecidableEq, Repr

def allowedTags : List String :=
  ["html","head","meta","title","link","body","main","header","footer","h1","h2","h3","p","ul","li","a","strong","code","pre","blockquote","span"]

def allowedTag (t : String) : Bool := allowedTags.contains t

def allowedAttrs : List String := ["href","integrity","rel","charset","name","content","lang"]

def attrSafe (a : String) : Bool :=
  allowedAttrs.contains a && !(a.startsWith "on")

def tokenSafe : Tok → Prop
  | .openTag t attrs => allowedTag t = true ∧ attrs.all attrSafe = true
  | .closeTag t => allowedTag t = true
  | .text => True
  | .comment => False

inductive WF : List Tok → List String → Prop where
  | nil : WF [] []
  | text {ts : List Tok} {stk : List String} : WF ts stk → WF (Tok.text :: ts) stk
  | openTag {t : String} {attrs : List String} {ts : List Tok} {stk : List String} :
      allowedTag t = true → attrs.all attrSafe = true → WF ts (t :: stk) →
      WF (Tok.openTag t attrs :: ts) (t :: stk)
  | closeTag {t : String} {ts : List Tok} {stk : List String} :
      allowedTag t = true → WF ts stk → WF (Tok.closeTag t :: ts) stk

theorem wf_tokenSafe {ts : List Tok} {stk : List String} (h : WF ts stk) :
    ∀ t ∈ ts, tokenSafe t := by
  induction h with
  | nil => intro t ht; simp at ht
  | text _ ih =>
      intro t ht
      rcases List.mem_cons.mp ht with rfl | ht'
      · trivial
      · exact ih t ht'
  | openTag halowed hattrs _ ih =>
      intro t ht
      rcases List.mem_cons.mp ht with rfl | ht'
      · exact ⟨halowed, hattrs⟩
      · exact ih t ht'
  | closeTag halowed _ ih =>
      intro t ht
      rcases List.mem_cons.mp ht with rfl | ht'
      · exact halowed
      · exact ih t ht'

theorem wf_no_comment {ts : List Tok} {stk : List String} (h : WF ts stk) :
    ∀ t ∈ ts, t ≠ Tok.comment := by
  intro t ht hm
  have hs := wf_tokenSafe h t ht
  subst hm
  exact hs

/--
info: 'wf_tokenSafe' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms wf_tokenSafe

/--
info: 'wf_no_comment' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms wf_no_comment
