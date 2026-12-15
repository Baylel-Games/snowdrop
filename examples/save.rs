//! Run with `cargo run --example save` on a native target. No graphics required.
//! Each invocation loads the previous launch count, increments it, and saves again.

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use serde::{Deserialize, Serialize};
    use snowdrop::save::SaveStore;

    #[derive(Default, Serialize, Deserialize)]
    struct Progress {
        launches: u32,
    }

    let store = SaveStore::new("SnowdropSaveExample")?;
    let mut progress = match store.load::<Progress>(1)? {
        Some(loaded) => {
            if loaded.recovered_from_backup {
                eprintln!("Recovered the previous save from backup.");
            }
            loaded.data
        }
        None => Progress::default(),
    };
    progress.launches += 1;
    store.save(&progress, 1)?;
    println!(
        "Launch {}. Saved in {}",
        progress.launches,
        store.directory().display()
    );
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn main() {}
