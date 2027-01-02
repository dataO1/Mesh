"""nix run .#stem-lab -- <command> ..."""
import importlib
import sys

COMMANDS = {
    "generate": "a new bass, drum or other stem for a track",
    "index": "prepares the library for the stem search",
    "fit": "tests the stem search on the library",
    "fitmodel": "trains and tests our own fit score",
    "link": "finds stems to link for suggested tracks",
    "mix": "mixes and bootlegs out of the stem search",
    "key": "compares key detection, also on single stems",
    "keymodel": "trains and tests a small key model on stems",
    "keymix": "trains and tests the key model on whole mixes",
}

if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] not in COMMANDS:
        print("Commands:\n" + "\n".join(f"  {k:10} {v}" for k, v in COMMANDS.items()))
        sys.exit(2)
    importlib.import_module(sys.argv[1]).main(sys.argv[2:])
