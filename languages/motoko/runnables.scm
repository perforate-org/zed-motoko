; Test and suite calls from mo:test, e.g. `test("name", func() { ... })`
(
  [
    (call_exp_object
      (var_exp
        (identifier) @run @_name)
      (par_exp
        .
        (lit_exp
          (text_literal) @MOTOKO_TEST_NAME)))
    (call_exp_block
      (var_exp
        (identifier) @run @_name)
      (par_exp
        .
        (lit_exp
          (text_literal) @MOTOKO_TEST_NAME)))
  ] @_motoko_test
  (#any-of? @_name "test" "suite")
  (#set! tag motoko-test)
)
