import json
from dataclasses import dataclass
from pathlib import Path
from typing import Literal

from pojo.runtime_info import RuntimeInfo


@dataclass(frozen=True)
class History:
    name: Literal["all", "slow"]

    def path(self) -> Path:
        return Path(".state") / f"{self.name}.json"

    def save(self, runtimes: list[RuntimeInfo]) -> None:
        values = [runtime.as_dict() for runtime in runtimes]
        content = json.dumps(values)
        self.path().write_text(content)

    def load(self, fail: bool) -> list[RuntimeInfo]:
        path = self.path()

        if not path.is_file():
            if fail:
                raise Exception(f"Runtimes were never determined: {self.name}")
            # return empty list if caller does not want to fail on missing data
            return []

        runtimes: list[RuntimeInfo] = []
        for runtime in json.loads(path.read_text()):
            runtime_info = RuntimeInfo.from_dict(runtime)
            runtimes.append(runtime_info)
        return runtimes
