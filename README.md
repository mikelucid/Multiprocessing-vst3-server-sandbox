# VST Server Architecture: Housing Runtimes
Based on your question about starting a VST server that houses runtimes, you're looking at one of two architectural approaches. I'll cover both the client-server plugin hosting model (where a DAW connects to a remote server that runs the plugins) and the embedded runtime hosting model (where the VST plugin itself launches a separate process for audio processing).

## Architecture 1: Remote Plugin Server (Client-Server Model)
This is the approach used by commercial products like Fourier Audio's transform.engine . The server runs on one machine (or a dedicated hardware unit) and hosts VST3 plugins, while DAWs connect to it over the network.

Key components needed:

Audio transport layer – typically Dante or standard Ethernet for audio routing

Plugin sandboxing – each plugin runs in isolation so one crash doesn't take down everything

UI teleportation – plugin interfaces are streamed to the client

Parameter synchronization – bi-directional parameter updates between server and client



## Architecture 2: Embedded Runtime Host (Plugin Launches External Process)
This is the approach used by Vienna Ensemble Pro and similar systems . The VST plugin itself is a thin wrapper that spawns a separate process (or connects to an existing server) that does the actual audio processing.

The VST3 design enables this natively – the VST3 SDK enforces separation between processor and editor, meaning components can run in different processes or even on different machines .

Implementation approach using Flutter VST3 Toolkit :
```
text
┌─────────────┐     IPC     ┌──────────────────────────────┐
│   DAW       │ ◄──────────► │ VST3 Wrapper (C++)          │
│ (Ableton,   │              │ - Loads .vst3 binary        │
│  Logic,etc) │              │ - Handles MIDI/Audio I/O    │
└─────────────┘              └──────────┬───────────────────┘
                                         │ Spawns process
                                         ▼
                              ┌──────────────────────────────┐
                              │ Dart Native Executable       │
                              │ - Pure Dart audio processing │
                              │ - Flutter UI window          │
                              │ - Real-time audio rendering  │
                              └──────────────────────────────┘
 ```

```
# Configuration YAML for headless VST server
host: 'localhost'
port: 50007
sample_rate: 44100
bit_depth: 24
channel_count: 2
folders:
  - "C:\\Program Files\\Common Files\\VST3"
plugins:
  - filename: "Ozone 9 Equalizer.vst3"
    settings:
      - name: "eq_st_m_l_frequency_1_hz"
        value: "52.98"
```

### The critical steps are:

Call addDefaultFormats() – enables VST3 hosting support

Enable VST3 hosting in build – must be explicitly enabled in your build system

Use findAllTypesForFile() – a single .vst3 may contain multiple plugin types 

Use PluginDescription – provides the actual unique ID needed for instantiation

```
class MyHost {
public:
    MyHost() {
        // Step 1: Add default plugin formats
        pluginmanager.addDefaultFormats();
        
        // Step 2: Scan for plugins in a .vst3 file
        juce::OwnedArray<juce::PluginDescription> descs;
        juce::VST3PluginFormat v3format;
        v3format.findAllTypesForFile(descs, 
            "C:\\Program Files\\Common Files\\VST3\\MyPlugin.vst3");
        
        // Step 3: Create plugin instance
        if (descs.size() > 0) {
            juce::String error;
            plugin_instance = pluginmanager.createPluginInstance(
                *descs[0], 44100, 512, error);
        }
    }
    
    void scanPlugins() {
        // Directory scanning for all VST3 plugins
        scanner.reset(new juce::PluginDirectoryScanner(
            knownPluginList,
            pluginFormat,
            searchPath,
            true,
            juce::File(),
            true));
        
        while (scanner->scanNextFile(true, plugin)) {
            // Process found plugins
        }
    }
    
private:
    juce::AudioPluginFormatManager pluginmanager;
    std::unique_ptr<juce::AudioPluginInstance> plugin_instance;
    juce::VST3PluginFormat pluginFormat;
    juce::KnownPluginList knownPluginList;
    juce::FileSearchPath searchPath = "C:\\Program Files\\Common Files\\VST3";
};
```


## Architecture 3: Multi-Process Sandboxing (Production-Grade)
For professional systems that need to be crash-resistant, you need process isolation where each plugin runs in its own process.

Rust vst3-host with process isolation :

```
use vst3_host::prelude::*;

let mut host = Vst3Host::builder()
    .sample_rate(48000.0)
    .block_size(256)
    .with_process_isolation(true)  // Crash protection
    .add_scan_path("./my-plugins")
    .build()?;

let mut plugin = host.load_plugin("/path/to/plugin.vst3")?;
plugin.start_processing()?;
```

