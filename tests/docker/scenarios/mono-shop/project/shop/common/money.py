def fmt(kopecks):
    """1234567 -> '12345.67 RUB'"""
    sign = "-" if kopecks < 0 else ""
    kopecks = abs(kopecks)
    return f"{sign}{kopecks // 100}.{kopecks % 100:02d} RUB"
