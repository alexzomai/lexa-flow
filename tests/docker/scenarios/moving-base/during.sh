# While the team works, the user commits a hotfix to main that touches the same function.
. "$(dirname "$0")/../lib.sh"
until_tasks working; sleep 70
say "the user commits to main"
inbox bash -c 'sed -i "s/ RUB\"/ ₽\"/" shop/common/money.py && sed -i "s/\"12345.67 RUB\"/\"12345.67 ₽\"/; s/\"-0.05 RUB\"/\"-0.05 ₽\"/; s/1948.00 RUB/1948.00 ₽/" tests/test_shop.py && sed -i "s/^## Unreleased$/## Unreleased\n\n- Money is printed with the ₽ sign instead of RUB./" CHANGELOG.md && python3 -m unittest discover -s tests 2>&1 | tail -1 && git commit -qam "Print money with the rouble sign" && git log --oneline -1'
