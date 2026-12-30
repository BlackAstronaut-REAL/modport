# Lost Infinity machine recipe parity

Last audited: 2026-12-13

This inventory records source-backed machine recipes recovered from the read-only Lost Infinity 1.12.2 decompile. It describes generic extraction/runtime capabilities; it is not a list of item-name-specific parser rules and is not an in-game certification.

## User-reported runtime regression — 2026-12-30

The user reports that most custom machine recipes fail in both the generated machine registry/runtime and JEI/EMI. This overrides the source-level support/test status below: the 31 source-backed records are an extraction inventory, **not a functioning machine certification**. Treat the affected machine recipe system as broken until each recovered recipe can be inserted, matched, processed, and output in a generated world. Viewer registration alone is not sufficient.
## Recovered machine recipes

| Machine | Recipe count | Input layout and matching | Runtime status |
|---|---:|---|---|
| Chemistry Table | 2 | Nine ordered selections over three physical ingredient slots; the selection buttons define the nine-step order. | Compiled sequence detection and nine-step consumption are covered by focused tests. In-game verification pending. |
| Fossil Combiner | 1 | Fifteen fixed slots, including intentional empty positions. Every occupied/empty position must match. | Compiled extraction retains empty entries and uses ordered slot matching. In-game verification pending. |
| Modulator | 16 | Six slots: the first two module slots may swap, the armor slot is fixed, and the final three ingot slots match as an unordered group. | Compiled matching-mode detection and ArmorSet nested-piece resolution are covered by regression tests. In-game verification pending. |
| Module Creator | 10 | Three unordered ingredients plus the required Module Container catalyst in a fourth input slot. | Compiled container-field recovery identifies the catalyst and the runtime consumes it with the three ingredients. In-game verification pending. |
| Nicronium Infuser | 1 | One input, one fuel slot, one output. Powerful Polarcronite burns for 1,000 ticks; processing takes 1,500 ticks. | Compiled fuel and cook-time recovery is covered by regression tests. In-game verification pending. |
| Sap Evaporator | 1 | One input, one fuel slot, one output. Pyre Log burns for 500 ticks; processing takes 100 ticks. | Compiled fuel and cook-time recovery is covered by regression tests. In-game verification pending. |

**Total recovered from the audited recipe classes: 31 recipes across six machine types.**

## Implementation notes

- Source and compiled discovery both link recipe declarations through the machine block entity, registered block, and GUI/menu association.
- The generated `ModMachineRecipes` runtime handles ordered and unordered recipes, the Modulator hybrid layout, catalyst slots, fuel-driven processing, and Chemistry Table selection sequences.
- JEI and EMI render Fossil Combiner's full 15-position layout (including blank positions), number Chemistry Table's nine ordered selections beside its three physical input slots, and show fuel burn ticks separately from cook ticks.
- Compiled-only discovery recognizes the nine-entry sequence pattern, the six-entry hybrid Modulator pattern, and the fifteen-slot empty-aware Fossil Combiner pattern.
- Armor outputs/inputs expressed as `ArmorInit.someSet.helmet` (or another armor piece) are recovered from the compiled `GETSTATIC` + `GETFIELD` chain and mapped to the corresponding piece registry identifier.
- The compiled fuel adapter reads the machine's `getItemBurnTime` and `getCookTime` helpers and resolves the referenced registered fuel item. It does not assume every one-input/three-slot machine is a furnace.
- Fuel-driven runtime matching now honors the declared input stack count and consumes that count per completed operation instead of always shrinking exactly one item.

The audited LIS classes use unit ingredient stacks. Other compiled machine recipe patterns involving non-unit ingredient counts, NBT-sensitive matching, dynamic outputs, side effects, or custom processing rules must remain explicitly unsupported until their behavior is recovered and tested.


## Generic stack-size recovery extension (2026-12-13)

Machine recipe extraction now preserves literal stack amounts for both source and compiled declarations. This includes result stacks and every ingredient slot, including repeated references to the same item with different counts. Compiled recovery accepts the legacy one-count and count-plus-metadata ItemStack constructors, including ICONST/BIPUSH/SIPUSH and LDC/LDC_W integer constants. Dynamic counts, zero/invalid counts, NBT-sensitive matching, and custom processing side effects remain explicitly unsupported instead of being replaced with guessed values.

Focused regression coverage exercises source declarations, compiled bytecode, repeated item IDs with different per-slot counts, output counts, and rejection of dynamic/invalid values. The audited 31 LIS machine recipes listed above still use unit ingredient counts; this extension is generic support for other recovered recipe definitions and does not change that inventory. Generated-world verification remains pending.

## Verification still required

Generated-code and parser tests do not prove the machine works in a live world. Test each machine for recipe matching, input consumption, output stacking, menu/GUI interaction, fuel/progress timing, save/reload, and multiplayer synchronization. Any recipe that remains `runtime_supported: false` in `port-analysis.json` needs a behavior-specific adapter rather than a silent fallback.
