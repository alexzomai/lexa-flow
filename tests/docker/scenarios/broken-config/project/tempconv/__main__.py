import sys

from .convert import c_to_f, f_to_c

USAGE = "usage: python3 -m tempconv <value> <c|f> <c|f>"


def main(argv):
    if len(argv) != 3 or (argv[1], argv[2]) not in (("c", "f"), ("f", "c")):
        print(USAGE, file=sys.stderr)
        return 2
    result = c_to_f(argv[0]) if argv[1] == "c" else f_to_c(argv[0])
    print(f"{result:.2f}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
