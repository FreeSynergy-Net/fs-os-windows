# fs-os-windows

The Windows family of the FreeSynergy operating-system contract: what only Windows can do behind the parts of `fs-core-os` (the platform-free contract). One crate per concern, beside each other in this repo; a program that wants only the contract pulls no family code. AI participation: written with Claude (Sonnet 5.5) in the FreeSynergy sessions; every change is reviewed.

State: no code yet. `fs-core-os` carries a null `WindowsNode` that answers every part `Away(not-answered)`; this family replaces one part at a time, each with rows, and never answers with the Unix or Linux behaviour.

Crates (planned, see `CHECKLIST.md`):
1. `fs-os-windows-peer`: the peer of a named-pipe client (the token user, the process image) and the boot clock.
2. The named-pipe link (`LinkKind::NamedPipe`: listen, accept, connect) lives in `fs-os-windows-peer` too: the part must be implemented in the crate of the node type.

Pattern: Null Object in the contract, replaced part by part here (Composite of family nodes, like `fs-os-unix-peer`).
