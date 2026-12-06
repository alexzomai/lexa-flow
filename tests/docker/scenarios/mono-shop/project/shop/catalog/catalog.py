PRODUCTS = [
    {"sku": "tea-100", "name": "Black tea, 100 g", "price": 34900},
    {"sku": "tea-250", "name": "Green tea, 250 g", "price": 79900},
    {"sku": "cup-01", "name": "Porcelain cup", "price": 125000},
    {"sku": "pot-02", "name": "Cast iron teapot", "price": 489000},
]


def find(sku):
    for product in PRODUCTS:
        if product["sku"] == sku:
            return product
    raise KeyError(sku)
