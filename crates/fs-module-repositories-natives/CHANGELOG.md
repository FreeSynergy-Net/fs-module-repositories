# Changelog

## 0.1.0
1. First version: the name of the module and the rows that the sheet registers in the object host.
2. The word `release.create` (`create_release`): a machine seat or a run creates a release in the state draft; the rules check the version, the tag (form and agreement with the version), the tag commit and the first state, the host does the rest.
3. The word `release.advance` (`advance_release`): a machine seat or a run moves a release one state forward; the state is read back from the host, the move must be the very next state, and the `DecisionGate` is asked before `published`. The sheet kind `releases` holds the read set so the module can read its state back.
4. The words `asset.create`, `pin.create`, `crate-owner.create` and `crate-source.create` (`create_pin`, `create_crate_owner`, `create_crate_source`): the rules check the row before the host; a crate has one source (the sources the principal owns are read back first; the `crate-sources` kind holds `records.read` for that).
5. `facts_of`: the facts of a head (only-docs, only-checklist, only-format, only-pins, code, security-list, frozen, loosens-test, touches-gate, tag-asked) as the names the review rules read; no class and no verdict is made here.
6. `DecisionGate`: the one gate of the module, bound to one commit. The class table, the rules and the switch are the module's own (the seeds of the decisions module); a caller hands in only the verdict rows of the asked repository and the observed facts of the head. `may_publish` and `may_land` answer yes only for the bound commit and only to a landable decision of the scope asked. `facts_of` uses the fact names of the decisions module (`fs_module_decision_review::fact`).
