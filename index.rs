use vst3_host::prelude::*;

let mut host = Vst3Host::builder()
    .sample_rate(48000.0)
    .block_size(256)
    .with_process_isolation(true)  // Crash protection
    .add_scan_path("./my-plugins")
    .build()?;

let mut plugin = host.load_plugin("/path/to/plugin.vst3")?;
plugin.start_processing()?;
