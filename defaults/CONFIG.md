# Configuration

The configuration should be placed in `$XDG_CONFIG_HOME/fed` or `$HOME/.config/fed`. It is a not
scriptable TOML configuration. Every file and directory is optional and can be ommitted to inherit
the defaults. Most config elements are also optional and inherit defaults when omitted, unless
specified otherwise. The configuration is loaded _and validated_ at startup. Invalid configuration
causes `fed` to print an error and return. Changes in the configuraiton require `fed` to be
restarted.

The directory structure can be seen bellow:

```text
fed/
├── config.toml
├── keybinds.toml
├── languages/
│   └── c.toml
└── themes/
    └── solarized.toml
```
