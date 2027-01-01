# Lost Infinity texture and block-model visual checklist

Last updated: 2027-01-01

This tracks user-reported Lost Infinity texture/model visibility defects. Automated resource tests do not replace generated-world visual checks.

## Placed blocks

- [~] **Nicronium Infuser** — missing texture when placed. The source idle and burning block models inherit `block/cube_all`, but provide separate `up`, `down`, and four side-face texture variables instead of the parent's required `all` variable. The generic model normalizer now switches this exact directional-face pattern to `block/cube`; regression coverage exercises both idle and burning models, confirms the legacy plural `textures/blocks` images are copied into the modern block atlas, and ensures correctly authored `cube_all` models are left alone.
  - [ ] Verify the idle texture, burning texture, top/bottom faces, and animated burning texture in a generated NeoForge 1.21.1 world.

## Newly reported issues

Add each additional user-observed missing, incorrect, or invisible texture here with the affected item/block and where it fails (inventory, hand, GUI, or placed world).
