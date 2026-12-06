import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def read_sales(path=None):
    path = Path(path or ROOT / "данные" / "продажи 2026.csv")
    with path.open(encoding="utf-8", newline="") as f:
        return [{**row, "количество": int(row["количество"]), "сумма": int(row["сумма"])} for row in csv.DictReader(f)]


def render(template_name, values):
    text = (ROOT / "отчёты" / template_name).read_text(encoding="utf-8")
    for key, value in values.items():
        text = text.replace("{{" + key + "}}", str(value))
    return text


def report(period="2026"):
    sales = [s for s in read_sales() if s["дата"].startswith(period)]
    return render("шаблон отчёта.md", {"period": period, "count": len(sales), "total": sum(s["сумма"] for s in sales)})
