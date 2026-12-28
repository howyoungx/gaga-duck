# Source me: Rust, the Windows linker and Wine, all kept beside the repository (nothing is installed on the machine).
# Where there is no such folder, those of this computer are used: README.md, 自己编, says which.
_here="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)"
TOOLS="${GAGA_TOOLCHAIN:-}"
_d="$_here"
while [ -z "$TOOLS" ] && [ "$_d" != / ]; do _d="$(dirname "$_d")"; [ -d "$_d/.toolchain/cargo" ] && TOOLS="$_d/.toolchain"; done
if [ -n "$TOOLS" ]; then
  export RUSTUP_HOME="$TOOLS/rustup" CARGO_HOME="$TOOLS/cargo"
  export PATH="$TOOLS/cargo/bin:$TOOLS/mingw/bin:$TOOLS/hangover/root/usr/bin:$PATH"
fi
export WINEDEBUG="${WINEDEBUG:--all}" WINEDLLOVERRIDES="mscoree,mshtml="
unset _here _d
