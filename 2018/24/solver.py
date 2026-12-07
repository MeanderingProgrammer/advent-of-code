import re
from dataclasses import dataclass
from typing import Self, override

from aoc import answer
from aoc.parser import Parser


@dataclass
class Group:
    id: int
    is_immune: bool
    units: int
    hp: int
    weaknesses: list[str]
    immunities: list[str]
    damage: int
    power: int
    damage_type: str
    initiative: int

    @property
    def dead(self) -> bool:
        return self.units <= 0

    def calculate_damage(self, o: Self) -> int:
        if self.damage_type in o.immunities:
            return 0
        elif self.damage_type in o.weaknesses:
            return self.power * 2
        else:
            return self.power

    def to_choose(self) -> tuple[int, int]:
        return self.power, self.initiative

    def to_target(self, o: Self) -> tuple[int, int, int]:
        return self.calculate_damage(o), o.power, o.initiative

    def hit(self, damage: int) -> None:
        self.units -= damage // self.hp
        self.power = self.units * self.damage

    @override
    def __eq__(self, o: object) -> bool:
        if not isinstance(o, Group):
            return NotImplemented
        return self.id == o.id


@dataclass(frozen=True)
class Battle:
    groups: list[Group]

    def simulate(self) -> None:
        previous = -1
        current = 0
        while len(self.groups) > 0 and previous != current:
            self.attack()
            previous = current
            current = self.winning_units()

    def attack(self) -> None:
        self.groups.sort(key=lambda group: group.to_choose(), reverse=True)
        assignments = self.assign_targets()
        assignments.sort(key=lambda assignment: assignment[0].initiative, reverse=True)
        for group, target in assignments:
            if not group.dead:
                damage = group.calculate_damage(target)
                target.hit(damage)
                if target.dead:
                    self.groups.remove(target)

    def assign_targets(self) -> list[tuple[Group, Group]]:
        assignments: list[tuple[Group, Group]] = []
        targets: set[int] = set()
        for group in self.groups:
            target = self.get_target(group, targets)
            if target is not None:
                assignments.append((group, target))
                targets.add(target.id)
        return assignments

    def get_target(self, group: Group, targets: set[int]) -> Group | None:
        options = self.get_category(immune=not group.is_immune)
        options = [option for option in options if option.id not in targets]
        options.sort(key=lambda option: group.to_target(option), reverse=True)
        if len(options) == 0:
            return None
        else:
            return None if group.calculate_damage(options[0]) == 0 else options[0]

    def immune_won(self) -> bool:
        immune = self.get_category(immune=True)
        infection = self.get_category(immune=False)
        return len(immune) > 0 and len(infection) == 0

    def get_category(self, *, immune: bool) -> list[Group]:
        return [group for group in self.groups if group.is_immune == immune]

    def winning_units(self) -> int:
        return sum([group.units for group in self.groups])


@answer.timer
def main() -> None:
    groups = Parser().line_groups()
    answer.part1(16086, part_1(groups))
    answer.part2(3957, part_2(groups))


def part_1(groups: list[list[str]]) -> int:
    battle = get_battle(groups, 0)
    battle.simulate()
    return battle.winning_units()


def part_2(groups: list[list[str]]) -> int:
    immune_boost = 0
    while True:
        immune_boost += 1
        battle = get_battle(groups, immune_boost)
        battle.simulate()
        if battle.immune_won():
            return battle.winning_units()


def get_battle(groups: list[list[str]], immune_boost: int) -> Battle:
    def parse_group(id: int, raw: str, boost: int, *, immune: bool) -> Group:
        traits: dict[str, list[str]] = {}
        match = re.search(r"\((.*)\)", raw)
        # Not all groups have associated traits
        if match is not None:
            for raw_trait in match.group(1).split("; "):
                trait_type, trait_values = raw_trait.split(" to ")
                traits[trait_type] = trait_values.split(", ")
        parts = raw.split()
        units = int(parts[0])
        damage = int(parts[-6]) + boost
        return Group(
            id=id,
            is_immune=immune,
            units=units,
            hp=int(parts[4]),
            weaknesses=traits.get("weak", []),
            immunities=traits.get("immune", []),
            damage=damage,
            power=units * damage,
            damage_type=parts[-5],
            initiative=int(parts[-1]),
        )

    result: list[Group] = []
    for value in groups[0][1:]:
        result.append(parse_group(len(result), value, immune_boost, immune=True))
    for value in groups[1][1:]:
        result.append(parse_group(len(result), value, 0, immune=False))
    return Battle(result)


if __name__ == "__main__":
    main()
