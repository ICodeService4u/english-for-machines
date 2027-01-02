use efmc_core::checker::{CheckStatus, LintStatus};
use efmc_core::lean_emit::emit_lean;
use efmc_core::spec_lock::{
    check_witness_bounds, extract_signature, verify_against_signature, WitnessBoundSpec,
};
use efmc_core::{
    check_source, find_lean_binary, format_report_human, lint_source, verify_lean_source,
};

#[test]
fn proves_vasile_motzkin_induction_and_sidon_witness() {
    let src = r#"
module ProvenSuite

def sum_sq(n: Nat) -> Nat :=
  if n == 0 then 0 else sum_sq(n - 1) + n * n

witness sidon_k7: ListInt := [1, 2, 5, 11, 19, 24, 26]

theorem sum_sq_formula:
  given n: Nat
  show 6 * sum_sq(n) == n * (n + 1) * (2 * n + 1)
proof
  claim base_case:
    given n: Nat where n == 0
    show 6 * sum_sq(n) == n * (n + 1) * (2 * n + 1)
    by eval

  claim inductive_step:
    given k: Nat
    assume ih: 6 * sum_sq(k) == k * (k + 1) * (2 * k + 1)
    assume rec: sum_sq(k + 1) == sum_sq(k) + (k + 1) * (k + 1)
    show 6 * sum_sq(k + 1) == (k + 1) * ((k + 1) + 1) * (2 * (k + 1) + 1)
    by ring

  conclude by induction(n, base_case, inductive_step)
end

theorem vasile_cyc3:
  given a: Int, b: Int, c: Int
  show 2 * (a^2 + b^2 + c^2)^2 >= 6 * (a^3 * b + b^3 * c + c^3 * a)
proof
  claim sos_cert:
    show 2 * (a^2 + b^2 + c^2)^2 >= 6 * (a^3 * b + b^3 * c + c^3 * a)
    by sos(
      (a^2 - 2*a*b + b*c - c^2 + c*a)^2
      + (b^2 - 2*b*c + c*a - a^2 + a*b)^2
      + (c^2 - 2*c*a + a*b - b^2 + b*c)^2
    )
  conclude by from(sos_cert)
end

theorem motzkin_cone_bound:
  given x: Nat, y: Nat, z: Int
  show x^4 * y^2 + x^2 * y^4 + z^6 >= 3 * x^2 * y^2 * z^2
proof
  claim motzkin_cert:
    show x^4 * y^2 + x^2 * y^4 + z^6 >= 3 * x^2 * y^2 * z^2
    by sos(
      (x * y * (x - y))^2
      + (z * (z^2 - x * y))^2
      + 2 * x * y * (z^2 - x * y)^2
    )
  conclude by from(motzkin_cert)
end

theorem sidon_7_in_26:
  show len(sidon_k7) == 7 and in_range(sidon_k7, 1, 26) and is_sidon(sidon_k7)
proof
  conclude by witness(sidon_k7)
end
"#;

    let out = check_source(src);
    let human = format_report_human("test.efm", src, &out.report);
    assert_eq!(out.report.status, CheckStatus::Proven, "report:\n{}", human);
    assert_eq!(out.report.error_count(), 0);
    assert_eq!(out.report.unproven_obligations, 0);
    assert!((out.report.r_final - 1.0).abs() < 1e-9);

    let lean = emit_lean(out.module.as_ref().unwrap());
    assert!(lean.contains("theorem vasile_cyc3"));
    assert!(lean.contains("#print axioms motzkin_cone_bound"));
    if find_lean_binary().is_some() {
        let lean_out = verify_lean_source(&lean, true).expect("live Lean 4 verification");
        assert!(!lean_out.contains("sorryAx"));
    }
}

#[test]
fn catches_false_claim_counterexample_efm0101() {
    let src = r#"
module FalseBound

conjecture naive_vasile_4var:
  given a: Int, b: Int, c: Int, d: Int
  show (a^2 + b^2 + c^2 + d^2)^2 >= 4 * (a^3 * b + b^3 * c + c^3 * d + d^3 * a)
proof
  conclude by unproven
end
"#;

    let out = check_source(src);
    assert_eq!(out.report.status, CheckStatus::Failed);
    assert!(out.report.diagnostics.iter().any(|d| d.code == "EFM0101"));
    assert!((out.report.r_final - 0.0).abs() < 1e-9);
}

#[test]
fn lint_returns_valid_on_unproven_skeleton_with_zero_math_leak() {
    let src = r#"
module ZeroLeakLint

witness w_slot: Nat := 0

theorem quad_nonneg:
  given x: Int
  show x^2 >= 0
proof
  claim step1:
    show x^2 >= 0
    by unproven
  conclude by from(step1)
end
"#;

    let out = lint_source(src);
    assert_eq!(out.report.status, LintStatus::Valid);
    assert_eq!(out.report.unproven_stubs, 1);
    assert_eq!(out.report.error_count(), 0);
}

#[test]
fn spec_lock_detects_statement_tampering_and_checks_witness_bounds() {
    let surface = r#"
module LockDemo

witness c0: Nat := 0

theorem bound_ok:
  given x: Int
  show x^2 + c0 >= 4
proof
  conclude by unproven
end
"#;
    let valid_solution = r#"
module LockDemo

witness c0: Nat := 4

theorem bound_ok:
  given x: Int
  show x^2 + c0 >= 4
proof
  conclude by sos(x^2 + 0)
end
"#;
    let tampered_solution = r#"
module LockDemo

witness c0: Nat := 0

theorem bound_ok:
  given x: Int
  show x^2 + c0 >= 0
proof
  conclude by sos(x^2)
end
"#;

    let sig = extract_signature(surface).expect("extract surface signature");
    assert!(verify_against_signature(valid_solution, &sig).is_ok());
    assert!(verify_against_signature(tampered_solution, &sig).is_err());

    let out = check_source(valid_solution);
    let module = out.module.expect("parsed valid solution");
    let bounds = vec![WitnessBoundSpec {
        name: "c0".to_string(),
        min: Some(4),
        max: Some(10),
        eq: None,
    }];
    let (ok, _) = check_witness_bounds(&module, &bounds);
    assert!(ok);
    let bad_bounds = vec![WitnessBoundSpec {
        name: "c0".to_string(),
        min: None,
        max: None,
        eq: Some(5),
    }];
    let (bad_ok, _) = check_witness_bounds(&module, &bad_bounds);
    assert!(!bad_ok);
}

#[test]
fn lean_emit_from_rewrites_cited_eq_and_clears_uncited_quantified_claims() {
    let src = r#"
module CoupledRecurrenceRegression

def seq_a(n: Nat) -> Int :=
  if n == 0 then 2 else 3 * seq_a(n - 1) - 4 * n + 6

def seq_b(n: Nat) -> Int :=
  if n == 0 then 1 else 2 * seq_b(n - 1) + n - 2

def seq_c(n: Nat) -> Int :=
  if n == 0 then 1 else 6 * seq_c(n - 1) + 5

theorem coupled_bound:
  given n: Nat, e0: Nat, k2: Nat, q1: Int, q2: Int
  show 2 * k2 * (q1^2 + q2^2) + e0 * ((seq_a(n) - 2 * n) * (seq_b(n) + n) + 4) >= 4 * k2 * q1 * q2 + e0 * (seq_c(n) + 5)
proof
  claim rec_base:
    show (seq_a(0) - 2 * 0) * (seq_b(0) + 0) + 4 == seq_c(0) + 5
    by eval
  claim rec_step:
    given k: Nat
    assume ih: (seq_a(k) - 2 * k) * (seq_b(k) + k) + 4 == seq_c(k) + 5
    assume ua: seq_a(k + 1) == 3 * seq_a(k) - 4 * (k + 1) + 6
    assume ub: seq_b(k + 1) == 2 * seq_b(k) + (k + 1) - 2
    assume uc: seq_c(k + 1) == 6 * seq_c(k) + 5
    show (seq_a(k + 1) - 2 * (k + 1)) * (seq_b(k + 1) + (k + 1)) + 4 == seq_c(k + 1) + 5
    by ring
  claim rec_id:
    show (seq_a(n) - 2 * n) * (seq_b(n) + n) + 4 == seq_c(n) + 5
    by induction(n, rec_base, rec_step)
  claim quad_nonneg:
    show 2 * k2 * (q1^2 + q2^2) >= 4 * k2 * q1 * q2
    by sos(2 * k2 * (q1 - q2)^2)
  conclude by from(quad_nonneg, rec_id)
end
"#;
    let out = check_source(src);
    assert_eq!(
        out.report.status,
        CheckStatus::Proven,
        "expected Proven, got: {:?}",
        out.report.diagnostics
    );
    let module = out.module.expect("parsed module");
    let lean = efmc_core::lean_emit::emit_lean(&module);
    assert!(
        lean.contains("try clear rec_step;"),
        "expected uncited quantified rec_step to be cleared before grind:\n{}",
        lean
    );
    assert!(
        lean.contains("try rw [rec_id];"),
        "expected cited equality rec_id to be rewritten before omega/grind:\n{}",
        lean
    );
}

#[test]
fn linear_equality_vanishing_locus_is_non_vacuous_while_contradiction_still_errors() {
    let valid_src = r#"
module MultiEqLocusRegression

theorem multi_eq_locus:
  given pt: Nat, qt: Nat where qt >= 1, pv: Nat, qv: Nat where qv >= 1
  where pt >= qt and 3 * pv >= qv
  show (pt - qt)^2 + (3 * pv - qv)^2 + (qt - 1)^2 >= 0
proof
  claim van:
    where (pt - qt) == 0 and (3 * pv - qv) == 0 and (qt - 1) == 0
    show (pt - qt)^2 + (3 * pv - qv)^2 + (qt - 1)^2 >= 0
    by sos(0)
  claim nonneg:
    show (pt - qt)^2 + (3 * pv - qv)^2 + (qt - 1)^2 >= 0
    by sos((pt - qt)^2 + (3 * pv - qv)^2 + (qt - 1)^2)
  conclude by from(nonneg)
end
"#;
    let out = check_source(valid_src);
    assert_eq!(
        out.report.status,
        CheckStatus::Proven,
        "expected Proven on satisfiable 3-equality locus, got: {:?}",
        out.report.diagnostics
    );

    let vacuous_src = r#"
module ContradictoryEq

theorem bad_locus:
  given pt: Nat, qt: Nat, pv: Nat, qv: Nat
  show pt >= 0
proof
  claim impossible:
    where (pt - qt) == 0 and (pt - qt) == 1
    show pt >= 0
    by linear
  conclude by linear
end
"#;
    let bad_out = check_source(vacuous_src);
    assert_eq!(bad_out.report.status, CheckStatus::Failed);
    assert!(
        bad_out.report.diagnostics.iter().any(|d| d.code == "EFM0401"),
        "expected EFM0401 on contradictory equalities, got: {:?}",
        bad_out.report.diagnostics
    );
}

#[test]
fn induction_handles_redeclared_outer_params_and_unused_nat_givens() {
    let src = r#"
module IndOuterAndUnusedCore

def s(n: Nat) -> Nat :=
  if n == 0 then 0 else s(n - 1) + 2

theorem p_core:
  given n: Nat, u: Nat
  show u * s(n) == 2 * u * n
proof
  claim b:
    given u: Nat
    show u * s(0) == 2 * u * 0
    by ring
  claim st:
    given k: Nat, u: Nat, r: Nat
    assume ih: u * s(k) == 2 * u * k
    show u * s(k + 1) == 2 * u * (k + 1)
    by ring
  conclude by induction(n, b, st)
end
"#;
    let out = check_source(src);
    assert_eq!(
        out.report.status,
        CheckStatus::Proven,
        "expected Proven, got: {:?}",
        out.report.diagnostics
    );
    let lean = efmc_core::lean_emit::emit_lean(&out.module.expect("parsed module"));
    assert!(
        lean.contains("have _h_base := b u") && lean.contains("have _h_step := st k u 0"),
        "expected outer u and unused r->0 in emitted Lean:\n{}",
        lean
    );
}

#[test]
fn from_claim_accepts_trivially_entailed_extra_guards_and_rejects_non_entailed() {
    // 1. Nat-typed enclosing params trivially entail `u >= 0`, `v >= 0`, `s >= 0`
    let ok_nat_src = r#"
module DemoTrivialNatGuardsCore

theorem p_nat_guards:
  given n: Nat, u: Nat, v: Nat, s: Nat
  show u + v + s >= 0
proof
  claim c:
    when u >= 0 and v >= 0 and s >= 0
    show u + v + s >= 0
    by linear
  conclude by c
end
"#;
    let ok_nat = check_source(ok_nat_src);
    assert_eq!(
        ok_nat.report.status,
        CheckStatus::Proven,
        "trivially entailed Nat guards in `when` must be citable via `conclude by c`: {:?}",
        ok_nat.report.diagnostics
    );
    assert_eq!(ok_nat.report.error_count(), 0);
    let ok_lean = efmc_core::lean_emit::emit_lean(&ok_nat.module.expect("module"));
    assert!(
        !ok_lean.contains("sorry"),
        "Lean emission for trivially guarded `by c` must not use sorry:\n{}",
        ok_lean
    );
    assert!(
        ok_lean.contains("(c (by "),
        "Lean emission must discharge `when` binder when citing `c`:\n{}",
        ok_lean
    );

    // 2. Enclosing theorem guard entails flipped comparison on Int var
    let ok_enclosing_guard_src = r#"
module DemoEnclosingGuardCore

theorem p_int_guarded:
  given x: Int where x >= 0
  show x + 1 >= 1
proof
  claim c:
    when 0 <= x
    show x + 1 >= 1
    by linear
  conclude by from(c)
end
"#;
    let ok_enc = check_source(ok_enclosing_guard_src);
    assert_eq!(
        ok_enc.report.status,
        CheckStatus::Proven,
        "enclosing guard `x >= 0` must entail `when 0 <= x`: {:?}",
        ok_enc.report.diagnostics
    );

    // 3. Soundness: non-entailed `when u >= 1` on `Nat` MUST still fail with EFM0209
    let bad_nat_src = r#"
module DemoNonTrivialNatGuardCore

theorem p_bad_nat:
  given n: Nat, u: Nat, v: Nat, s: Nat
  show u + v + s >= 0
proof
  claim c:
    when u >= 1
    show u + v + s >= 0
    by linear
  conclude by c
end
"#;
    let bad_nat = check_source(bad_nat_src);
    assert_eq!(bad_nat.report.status, CheckStatus::Failed);
    assert!(
        bad_nat.report.diagnostics.iter().any(|d| d.code == "EFM0209"),
        "non-entailed `when u >= 1` must fail with EFM0209: {:?}",
        bad_nat.report.diagnostics
    );

    // 4. Soundness: `when v >= 0` on `Int` without enclosing guard MUST fail with EFM0209
    let bad_int_src = r#"
module DemoNonTrivialIntGuardCore

theorem p_bad_int:
  given v: Int
  show v^2 >= 0
proof
  claim c:
    when v >= 0
    show v^2 >= 0
    by sos(v^2)
  conclude by c
end
"#;
    let bad_int = check_source(bad_int_src);
    assert_eq!(bad_int.report.status, CheckStatus::Failed);
    assert!(
        bad_int.report.diagnostics.iter().any(|d| d.code == "EFM0209"),
        "non-entailed `when v >= 0` on `Int` must fail with EFM0209: {:?}",
        bad_int.report.diagnostics
    );
}

#[test]
fn conclude_by_sos_claim_ref_accepts_proven_and_surfaces_failed_claim_error() {
    // 1. Proven claim referenced via `conclude by sos(sos_cert)` (including trivial Nat guard) passes & emits clean Lean
    let ok_src = r#"
module DemoSosClaimRefCore

theorem quad_ge:
  given x: Nat, y: Nat
  show x^2 + y^2 >= 2 * x * y
proof
  claim sos_cert:
    when x >= 0 and y >= 0
    show x^2 + y^2 >= 2 * x * y
    by sos((x - y)^2)
  conclude by sos(sos_cert)
end
"#;
    let ok_lint = lint_source(ok_src);
    assert_eq!(
        ok_lint.report.status,
        LintStatus::Valid,
        "lint must accept `conclude by sos(sos_cert)` for unconditionally citable claim: {:?}",
        ok_lint.report.diagnostics
    );
    let ok_out = check_source(ok_src);
    assert_eq!(
        ok_out.report.status,
        CheckStatus::Proven,
        "proven claim referenced via `conclude by sos(sos_cert)` must pass: {:?}",
        ok_out.report.diagnostics
    );
    assert_eq!(ok_out.report.error_count(), 0);
    let ok_lean = emit_lean(ok_out.module.as_ref().expect("module"));
    assert!(
        !ok_lean.contains("sorry"),
        "Lean emission for `conclude by sos(sos_cert)` must not contain sorry:\n{}",
        ok_lean
    );
    assert!(
        !ok_lean.contains("h_sos_nonneg : (0 : Int) ≤ (sos_cert"),
        "Lean emission must treat `by sos(sos_cert)` as a claim ref, not an Int expr:\n{}",
        ok_lean
    );
    if find_lean_binary().is_some() {
        let stdout = verify_lean_source(&ok_lean, true).expect("live Lean 4 verification");
        assert!(!stdout.contains("sorryAx"), "stdout:\n{}", stdout);
    }

    // 2. Failed claim (`EFM0205`) referenced via `conclude by sos(bad_sos)` surfaces `EFM0205` first (no bogus `EFM0302`) + targeted hint
    let failed_claim_src = r#"
module DemoSosFailedClaimCore

theorem quad_ge_fail:
  given x: Int, y: Int
  show x^2 + y^2 >= 2 * x * y
proof
  claim bad_sos:
    show x^2 + y^2 >= 2 * x * y
    by sos((x + y)^2)
  conclude by sos(bad_sos)
end
"#;
    let failed_out = check_source(failed_claim_src);
    assert_eq!(failed_out.report.status, CheckStatus::Failed);
    assert!(
        !failed_out.report.diagnostics.iter().any(|d| d.code == "EFM0302"),
        "must not mask failed claim with EFM0302: {:?}",
        failed_out.report.diagnostics
    );
    assert_eq!(
        failed_out.report.diagnostics[0].code,
        "EFM0205",
        "underlying EFM0205 claim error must be surfaced first: {:?}",
        failed_out.report.diagnostics
    );
    assert!(
        failed_out.report.diagnostics.iter().any(|d| {
            d.code == "EFM0209"
                && d.help
                    .as_deref()
                    .map(|h| h.contains("conclude by bad_sos"))
                    .unwrap_or(false)
        }),
        "expected EFM0209 with targeted `conclude by bad_sos` hint: {:?}",
        failed_out.report.diagnostics
    );

    // 3. Soundness: non-entailed local guard MUST still fail with EFM0209
    let guarded_src = r#"
module DemoSosGuardedClaimCore

theorem guarded_fail:
  given x: Nat
  show x^2 >= 0
proof
  claim g_cert:
    when x >= 1
    show x^2 >= 0
    by sos(x^2)
  conclude by sos(g_cert)
end
"#;
    let guarded_out = check_source(guarded_src);
    assert_eq!(guarded_out.report.status, CheckStatus::Failed);
    assert!(
        guarded_out.report.diagnostics.iter().any(|d| d.code == "EFM0209"),
        "non-entailed guard on claim cited via `by sos(g_cert)` must fail with EFM0209: {:?}",
        guarded_out.report.diagnostics
    );

    // 4. Genuine unknown identifier still fails with EFM0302, and real Nat var `by sos(x)` still passes
    let unknown_src = r#"
module DemoSosUnknownCore

theorem unk:
  given x: Nat
  show x >= 0
proof
  conclude by sos(no_such_claim)
end
"#;
    let unk_out = check_source(unknown_src);
    assert_eq!(unk_out.report.status, CheckStatus::Failed);
    assert!(unk_out.report.diagnostics.iter().any(|d| d.code == "EFM0302"));

    let var_sos_src = r#"
module DemoSosNatVarCore

theorem nat_var:
  given x: Nat
  show x >= 0
proof
  conclude by sos(x)
end
"#;
    let var_out = check_source(var_sos_src);
    assert_eq!(
        var_out.report.status,
        CheckStatus::Proven,
        "real Nat variable in `by sos(x)` must still verify normally: {:?}",
        var_out.report.diagnostics
    );
}

#[test]
fn cone_nonneg_accepts_repeated_square_factors_and_rejects_negated_or_odd() {
    let ok_src = r#"
module RepeatedSquareConeCore

theorem sq_mul_self:
  given a: Int, b: Int
  show a^2 + b^2 >= 2 * a * b
proof
  conclude by sos((a - b) * (a - b))
end

theorem sq_nat_prefix:
  given c: Nat, a: Int, b: Int
  show c * a^2 + c * b^2 >= 2 * c * a * b
proof
  conclude by sos(c * (a - b) * (a - b))
end

theorem sq_int_nonneg_prefix:
  given c: Int where c >= 0, a: Int, b: Int
  show c * a^2 + c * b^2 >= 2 * c * a * b
proof
  conclude by sos(c * (a - b) * (a - b))
end

theorem sq_interleaved_factor:
  given c: Nat, a: Int, b: Int
  show c * a^2 + c * b^2 >= 2 * c * a * b
proof
  conclude by sos((a - b) * c * (a - b))
end

theorem sq_canonical_poly_pair:
  given a: Int, b: Int
  show a^2 + b^2 >= 2 * a * b
proof
  conclude by sos((a - b) * (-b + a))
end

theorem sq_pow_combined_even:
  given a: Int, b: Int
  show (a - b)^4 >= 0
proof
  conclude by sos((a - b)^3 * (a - b))
end

theorem pos_mul_repeated_square:
  given a: Int, b: Int, x: Int
  show (a - b)^2 * x^2 >= 0
proof
  claim mult_ge:
    show ((a - b) * (a - b)) * ((a - b)^2 * x^2) >= 0
    by sos((a - b)^4 * x^2)
  claim zero_case:
    when a - b == 0
    show (a - b)^2 * x^2 >= 0
    by sos(0)
  conclude by pos_mul((a - b) * (a - b), mult_ge, zero_case)
end
"#;
    let out = check_source(ok_src);
    let human = format_report_human("repeated_sq.efm", ok_src, &out.report);
    assert_eq!(out.report.status, CheckStatus::Proven, "report:\n{}", human);
    assert_eq!(out.report.error_count(), 0);

    let lean = emit_lean(out.module.as_ref().unwrap());
    assert!(!lean.contains("sorry"), "Lean emission used sorry:\n{}", lean);
    assert!(
        lean.contains("efm_sq_nonneg"),
        "expected efm_sq_nonneg in Lean output:\n{}",
        lean
    );
    if find_lean_binary().is_some() {
        let stdout = verify_lean_source(&lean, true)
            .unwrap_or_else(|e| panic!("failed Lean 4:\n{}\n--- lean ---\n{}", e, lean));
        assert!(!stdout.contains("sorryAx"), "used sorryAx:\n{}", stdout);
    }

    // Soundness 1: P * (-P) = -(a - b)^2 MUST STILL FAIL with EFM0206!
    // Use a true goal so the counterexample fuzzer passes and `check_cone_nonneg` is exercised directly.
    let neg_pair_src = r#"
module NegPairRejectCore

theorem bad_neg_pair:
  given a: Int, b: Int
  show (a - b)^2 + (a - b) * (b - a) >= 0
proof
  conclude by sos((a - b)^2 + (a - b) * (b - a))
end
"#;
    let neg_out = check_source(neg_pair_src);
    assert_eq!(neg_out.report.status, CheckStatus::Failed);
    assert!(
        neg_out.report.diagnostics.iter().any(|d| d.code == "EFM0206"),
        "(a - b) * (b - a) must fail with EFM0206: {:?}",
        neg_out.report.diagnostics
    );

    // Soundness 2: odd multiplicity 3 MUST STILL FAIL with EFM0206!
    // `(a - b)^4 + (a - b)^3 + 1 >= 0` is true for all Int, so only `check_cone_nonneg` rejects it.
    let odd_mult_src = r#"
module OddMultRejectCore

theorem bad_odd_mult:
  given a: Int, b: Int
  show (a - b)^4 + (a - b)^3 + 1 >= 0
proof
  conclude by sos((a - b)^4 + (a - b) * (a - b) * (a - b) + 1)
end
"#;
    let odd_out = check_source(odd_mult_src);
    assert_eq!(odd_out.report.status, CheckStatus::Failed);
    assert!(
        odd_out.report.diagnostics.iter().any(|d| d.code == "EFM0206"),
        "(a - b) * (a - b) * (a - b) must fail with EFM0206: {:?}",
        odd_out.report.diagnostics
    );

    // Soundness 3: safe/total non-poly structural equality pairs, while partial `Div` does NOT.
    use efmc_core::algebra::check_cone_nonneg;
    use efmc_core::ast::{BinaryOp, Expr, ExprKind};
    use efmc_core::span::Span;
    use std::collections::{BTreeSet, HashMap};

    let s1 = Span { start: 0, end: 1, line: 1, col: 1 };
    let s2 = Span { start: 10, end: 11, line: 1, col: 11 };
    let mk_if = |sp: Span| Expr {
        kind: ExprKind::If {
            cond: Box::new(Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Ge,
                    left: Box::new(Expr { kind: ExprKind::Var("x".into()), span: sp }),
                    right: Box::new(Expr { kind: ExprKind::IntLit(0), span: sp }),
                },
                span: sp,
            }),
            then_branch: Box::new(Expr { kind: ExprKind::Var("a".into()), span: sp }),
            else_branch: Box::new(Expr { kind: ExprKind::Var("b".into()), span: sp }),
        },
        span: sp,
    };
    let if_sq = Expr {
        kind: ExprKind::Binary {
            op: BinaryOp::Mul,
            left: Box::new(mk_if(s1)),
            right: Box::new(mk_if(s2)),
        },
        span: s1,
    };
    let empty_set = BTreeSet::new();
    let empty_defs = HashMap::new();
    assert!(
        check_cone_nonneg(&if_sq, &empty_set, &[], &[], &empty_defs).is_ok(),
        "identical total `if` factors with different spans should pass cone check"
    );

    let mk_div = |sp: Span| Expr {
        kind: ExprKind::Binary {
            op: BinaryOp::Div,
            left: Box::new(Expr { kind: ExprKind::Var("a".into()), span: sp }),
            right: Box::new(Expr { kind: ExprKind::Var("b".into()), span: sp }),
        },
        span: sp,
    };
    let div_sq = Expr {
        kind: ExprKind::Binary {
            op: BinaryOp::Mul,
            left: Box::new(mk_div(s1)),
            right: Box::new(mk_div(s2)),
        },
        span: s1,
    };
    assert!(
        check_cone_nonneg(&div_sq, &empty_set, &[], &[], &empty_defs).is_err(),
        "non-total division `(a / b) * (a / b)` must NOT be paired"
    );
}
