from shop.catalog import catalog
from shop.common import money


class Cart:
    def __init__(self):
        self.lines = {}

    def add(self, sku, quantity=1):
        if quantity < 1:
            raise ValueError("quantity must be positive")
        catalog.find(sku)
        self.lines[sku] = self.lines.get(sku, 0) + quantity

    def total(self):
        return sum(catalog.find(sku)["price"] * n for sku, n in self.lines.items())

    def receipt(self):
        rows = [f"{catalog.find(sku)['name']} x{n}: {money.fmt(catalog.find(sku)['price'] * n)}" for sku, n in self.lines.items()]
        return "\n".join(rows + [f"Total: {money.fmt(self.total())}"])
