from dataclasses import dataclass
from pathlib import Path

from pojo.day import Day


@dataclass(frozen=True)
class Java:
    name: str = "java"
    file: str = "src/Solver.java"
    cmd: str = "gradle"

    def build(self) -> list[list[str]]:
        return [
            ["./gradlew", "build", "-q"],
        ]

    def test(self) -> list[str]:
        return ["./gradlew", "test"]

    def run(self, day: Day, args: list[str]) -> list[str]:
        task = Java.task(day)
        args = [] if len(args) == 0 else [f'--args="{" ".join(args)}"']
        return ["./gradlew", f":{task}:run", "-q", *args]

    def setup(self, day: Day) -> None:
        with Path("settings.gradle.kts").open("a") as f:
            f.write("\n")
            f.write(f'include("{Java.task(day)}")\n')
            f.write(f'project(":{Java.task(day)}").projectDir = file("{day.dir()}")\n')

    @staticmethod
    def task(day: Day) -> str:
        return f"{day.year}-{day.day}"
