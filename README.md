# V Utils

<img width="800" height="552" alt="drums" src="https://github.com/user-attachments/assets/71b0413d-a260-443a-90de-db23df597c66" />

Miscellaneous SR2 tools.

## Tools

- **v_modelview**  
  GUI model viewer with miscellaneous utilities.
  Limited support for smesh and cmesh.
- **v_packer**  
  CLI Packfile extractor/packer. Not as good as what existed before, but it works.
- **v_chunk_assembler**  
  CLI. Breaks chunk blocks into separate files (static geometry, lights, etc)  
  and also puts them back together.

## Libraries

- **v_types**  
  SR2 data types.
  Contains 1:1 on-disk structs and also
  temporary(?) duplicates rearranged for reversing work.
  The end goal is to build a good types library for modding tools.
  Every update for now will be some kind of breaking change.

## Developers

The project is licensed under MPL-2.0

### Continuous Integration

Pull requests are gatekept by [this workflow.](https://github.com/sevonj/v_utils/blob/master/.github/workflows/ci.yml) It will check if the code

- builds (duh)
- passes unit tests (run `cargo test`)
- has linter warnings (run `cargo clippy`)
- is formatted (run `cargo fmt`)
