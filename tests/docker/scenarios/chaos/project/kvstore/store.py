class Store:
    def __init__(self):
        self.items = {}

    def set(self, key, value):
        if not isinstance(key, str) or not key:
            raise ValueError("key must be a non-empty string")
        self.items[key] = value

    def get(self, key, default=None):
        return self.items.get(key, default)

    def delete(self, key):
        return self.items.pop(key, None) is not None
