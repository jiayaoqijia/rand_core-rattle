# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes.

This library is an interface. It makes no random numbers, and nothing here says how good a generator is: whether its
output can be predicted, how long its period is, or whether its seed was secret. The marks `CryptoRng` and
`TryCryptoRng` are promises of whoever writes an impl, and no proof checks them.

## Report a bug

Please report security bugs [privately on
GitHub](https://github.com/jiayaoqijia/rand_core-rattle/security/advisories/new), and not in a public issue. Say which
commit you used, and give the generator and the calls that show the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, such as a word of a block that is given twice or left out.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report: the proofs say nothing about randomness, time, memory use or timing attacks,
a buffer isn't wiped when it is dropped unless the generator's `drop` does it, and a program can end because it has no
stack or heap left.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
