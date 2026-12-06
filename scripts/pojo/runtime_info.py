from dataclasses import dataclass
from typing import Any, Self

from pojo.day import Day


@dataclass(frozen=True)
class RuntimeInfo:
    day: Day
    language: str
    runtime: float
    execution: float

    @classmethod
    def from_dict(cls, value: dict[str, Any]) -> Self:
        return cls(
            day=Day(
                year=str(value["year"]),
                day=str(value["day"]).zfill(2),
            ),
            language=value["language"],
            runtime=value["runtime"],
            execution=value["execution"],
        )

    def as_dict(self) -> dict[str, Any]:
        return {
            "year": int(self.day.year),
            "day": int(self.day.day),
            "language": self.language,
            "runtime": round(self.runtime, 3),
            "execution": round(self.execution, 3),
        }
