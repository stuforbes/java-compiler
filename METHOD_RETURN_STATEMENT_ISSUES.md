Worth fixing

x. return 5; in a void method now compiles without complaint. The value is pushed, then instruction_for(Void) gives a plain Return. The JVM allows values left on the stack at a return, so the verifier won't catch this either. javac reports it as an error. The reverse case, a bare return; in an int method, at least fails verification. Both cases are cheap to catch now in from_return: Some(_) with Void, or None with anything other than Void, should give a CompileError.
2. The committed #[ignore] tests point at sample files that aren't committed. InstanceMethodCallFromStaticContext.java and InstanceMethodParameter.java are still untracked. On a fresh checkout, cargo test -- --ignored fails because the files are missing, not because of the bug the tests describe. Commit the samples with the tests.
x. The return type is now worked out in two places. build_method calls map_data_type for the return type, but the symbol table already holds it in MethodSymbol.return_type, and the descriptor is read from the symbol table a few lines further down. If the two ever drift apart, the descriptor and the return instruction will disagree. Take it from symbol_table().method_named(..) instead, either cloning the DataType or storing the method name, as discussed earlier.

Simplifications

4. The check-then-expect pair plus IllegalMethodStack. has_scoped_method() followed by an expect that can't fail is two steps for one job. Have the getter return a CompileResult<&DataType> using ok_or(...), and from_return becomes a single ?. Also, "method stack" doesn't describe what went wrong, so something like NoEnclosingMethod would read better.
5. Naming. The field is this_method, but the methods are named *_scoped_method. In this codebase "scoped" already means the receiver of a call (scoped_object), so current_method or this_method throughout would avoid confusing the two.

Nits

6. &self.this_method.as_ref().expect(..) has an extra &, which clippy flags as needless_borrow.
7. .not() with use std::ops::Not is unusual; ! is the idiomatic form.
8. In from_return, the None branch could use instruction_for(Void), which would put all return instructions in one place. If you do item 1, this goes away anyway.
9. The commit also marks an unrelated CODE_REVIEW.md item done. That's harmless, but it would sit better in its own commit.

One limit of the test: aMethod is never called, so it only proves the class passes verification, not that 5 comes back. That's acceptable for now, because println(int) would also need overload resolution, which isn't supported yet.