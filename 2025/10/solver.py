import sys
from dataclasses import dataclass
from math import sumprod
from typing import ClassVar, Self

from aoc import answer
from aoc.parser import Parser
from aoc.search import Search


@dataclass(frozen=True)
class Matrix:
    EPSILON: ClassVar[float] = 1e-9

    rows: int
    cols: int
    data: list[list[float]]

    @classmethod
    def new(cls, data: list[list[float]]) -> Self:
        rows = len(data)
        cols = len(data[0])
        assert all(len(row) == cols for row in data)
        return cls(rows=rows, cols=cols, data=data)

    @classmethod
    def zero(cls, value: float) -> bool:
        return abs(value) < cls.EPSILON

    def rref(self, n: int) -> None:
        row = 0
        for col in range(n):
            if row == self.rows:
                break

            pivot = max(range(row, self.rows), key=lambda r: abs(self.data[r][col]))
            if self.zero(self.data[pivot][col]):
                continue
            self.data[row], self.data[pivot] = self.data[pivot], self.data[row]

            divisor = self.data[row][col]
            for c in range(col, self.cols):
                self.data[row][c] /= divisor

            for r in range(self.rows):
                if r == row:
                    continue
                factor = self.data[r][col]
                if self.zero(factor):
                    continue
                for c in range(col, self.cols):
                    self.data[r][c] -= factor * self.data[row][c]

            row += 1


@dataclass(frozen=True)
class Machine:
    diagram: list[bool]
    joltage: list[int]
    buttons: list[list[int]]

    @classmethod
    def new(cls, s: str) -> Self:
        def csv(s: str) -> list[int]:
            # "(1,2)" | [1, 2]
            # "{1,2}" | [1, 2]
            values = s[1:-1].split(",")
            return [int(value) for value in values]

        # "[.#] (1) (1,2) (2) {1,2}"
        parts = s.split()
        # "[.#]" | [false, true]
        diagram = [ch == "#" for ch in parts.pop(0)[1:-1]]
        # "{1,2}" | [1, 2]
        joltage = csv(parts.pop())
        # ["(1)", "(1,2)", "(2)"] | [[1], [1, 2], [2]]
        buttons = [csv(button) for button in parts]
        return cls(diagram, joltage, buttons)

    def start(self) -> int:
        search = Search[tuple[bool, ...]](
            start=tuple([False] * len(self.diagram)),
            end=tuple(self.diagram),
            neighbors=self.neighbors,
        )
        result = search.bfs()
        assert result is not None
        return result

    def neighbors(self, state: tuple[bool, ...]) -> list[tuple[bool, ...]]:
        result: list[tuple[bool, ...]] = []
        for button in self.buttons:
            neighbor = list(state)
            for value in button:
                neighbor[value] = not neighbor[value]
            result.append(tuple(neighbor))
        return result

    def configure(self) -> int:
        data: list[list[float]] = []
        for i, joltage in enumerate(self.joltage):
            row: list[float] = []
            for button in self.buttons:
                row.append(1 if i in button else 0)
            row.append(joltage)
            data.append(row)

        matrix = Matrix.new(data=data)
        n = len(self.buttons)
        matrix.rref(n)

        free = list(range(n))
        pivots: list[list[float]] = []
        for row in matrix.data:
            value = next((i for i in range(n) if not Matrix.zero(row[i])), None)
            if value is not None:
                free.remove(value)
                pivots.append(row)
            else:
                assert Matrix.zero(row[n])

        if len(free) == 0:
            return sum(round(row[n]) for row in pivots)

        equations = [([row[i] for i in free], row[n]) for row in pivots]
        bounds = [
            min((self.joltage[j] for j in self.buttons[i]), default=0) for i in free
        ]

        best = sys.maxsize
        presses = [0] * len(free)
        while True:
            total = sum(presses)
            valid = True
            for coefficients, target in equations:
                value = target - sumprod(coefficients, presses)
                rounded = round(value)
                total += rounded
                if rounded < 0.0 or not Matrix.zero(value - rounded) or total >= best:
                    valid = False
                    break
            if valid:
                best = min(best, total)
            i = next((i for i in range(len(free)) if presses[i] < bounds[i]), None)
            if i is None:
                break
            for j in range(i):
                presses[j] = 0
            presses[i] += 1
        return best


@answer.timer
def main() -> None:
    lines = Parser().lines()
    machines = [Machine.new(line) for line in lines]
    answer.part1(522, sum(machine.start() for machine in machines))
    answer.part2(18105, sum(machine.configure() for machine in machines))


if __name__ == "__main__":
    main()
