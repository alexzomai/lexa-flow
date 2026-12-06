from decimal import Decimal


def c_to_f(c):
    return Decimal(c) * 9 / 5 + 32


def f_to_c(f):
    return (Decimal(f) - 32) * 5 / 9
