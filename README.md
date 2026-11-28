# Rember

An alias-like command saving CLI tool written in Rust.

Allows saving long commands without opening a text editor, while also allowing
nesting, which are the main strengths of this as opposed to just using .bashrc
or .zshrc aliasing.

## Installation

```bash
git clone https://github.com/tasty-bread/rember.git
cd rember
cargo install --path . --root ~/.local --force
```

I recommend creating a separate .bashrc or .zshrc alias for rember that is
shorter (a bit ironic but it is just 1 alias as opposed to many)

## Usage

To save a command:

```sh
rember + "<command>" saved_name
```

To remove a command:

```sh
rember - saved_name
```

To run a command:

```sh
rember saved_name
```

List saved entries:

```sh
rember -l
```

For help:

```sh
rember -h
```

## Examples

Saving an ssh command for a server

```sh
# save one time
rember + "ssh user@long_server_ip_aagh" serv
# use the saved command as many times as wanted
rember serv
```

You can also nest using rember, as such:

```sh
# save 2 commands to play sounds using paplay
rember + "paplay ~/Music/boom.mp3" boom_sound
rember + "paplay ~/Music/splat.mp3" splat_sound
# nest
rember + "rember boom_sound; rember splat_sound" boom_then_splat
# play sound
rember boom_then_splat
```
