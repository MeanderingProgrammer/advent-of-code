const std = @import("std");
const Allocator = std.mem.Allocator;
const List = std.array_list.Managed;

const aoc = @import("aoc");
const answer = aoc.answer;

const Warehouse = struct {
    allocator: Allocator,
    grid: aoc.Grid(u8),
    position: aoc.Point,

    fn init(allocator: Allocator, lines: List([]const u8), wide: bool) !Warehouse {
        var grid = aoc.Grid(u8).init(allocator);
        try grid.addLines(if (wide) try enlarge(allocator, lines) else lines);
        const start = (try grid.getValues('@')).getLast();
        try grid.put(start, '.');
        return .{
            .allocator = allocator,
            .grid = grid,
            .position = start,
        };
    }

    fn enlarge(allocator: Allocator, lines: List([]const u8)) !List([]const u8) {
        var result = List([]const u8).init(allocator);
        for (lines.items) |line| {
            var l = List(u8).init(allocator);
            for (line) |ch| {
                if (ch == 'O') {
                    try l.append('[');
                    try l.append(']');
                } else if (ch == '@') {
                    try l.append('@');
                    try l.append('.');
                } else {
                    try l.appendNTimes(ch, 2);
                }
            }
            try result.append(l.items);
        }
        return result;
    }

    fn go(self: *Warehouse, direction: aoc.Direction) !void {
        if (try self.move(direction)) |points| {
            self.position = self.position.plus(direction.point());
            var unset_it = points.iterator();
            while (unset_it.next()) |entry| {
                const point = entry.key_ptr.*;
                try self.grid.put(point, '.');
            }
            var set_it = points.iterator();
            while (set_it.next()) |entry| {
                const point = entry.key_ptr.*;
                const value = entry.value_ptr.*;
                try self.grid.put(point.plus(direction.point()), value);
            }
        }
    }

    fn move(self: *Warehouse, direction: aoc.Direction) !?aoc.Grid(u8) {
        var result = aoc.Grid(u8).init(self.allocator);
        try result.put(self.position, '.');
        while (true) {
            var additional = aoc.Set(aoc.Point).init(self.allocator);
            var exiting_it = result.points();
            while (exiting_it.next()) |p| {
                const point = p.*.plus(direction.point());
                if (!result.contains(point)) {
                    const value = self.grid.get(point).?;
                    if (value == '#') {
                        return null;
                    } else if (value == 'O') {
                        try additional.add(point);
                    } else if (value == '[') {
                        try additional.add(point);
                        try additional.add(point.plus(aoc.Direction.e.point()));
                    } else if (value == ']') {
                        try additional.add(point);
                        try additional.add(point.plus(aoc.Direction.w.point()));
                    }
                }
            }
            if (additional.size() == 0) {
                return result;
            } else {
                var additional_it = additional.iterator();
                while (additional_it.next()) |p| {
                    const point = p.*;
                    try result.put(point, self.grid.get(point).?);
                }
            }
        }
        return null;
    }

    fn gps(self: Warehouse) i64 {
        var result: i64 = 0;
        var points = self.grid.points();
        while (points.next()) |point| {
            const value = self.grid.get(point.*).?;
            if (value == 'O' or value == '[') {
                result += ((100 * point.y) + point.x);
            }
        }
        return result;
    }
};

pub fn main(init: std.process.Init) !void {
    try answer.timer(init, solution);
}

fn solution(init: std.process.Init) !void {
    const groups = try aoc.Reader.init(init).groups();
    const lines = groups.items[0];
    const directions = try getDirections(init.arena.allocator(), groups.items[1]);
    answer.part1(init.io, i64, 1442192, try solve(init.arena.allocator(), lines, false, directions));
    answer.part2(init.io, i64, 1448458, try solve(init.arena.allocator(), lines, true, directions));
}

fn getDirections(allocator: Allocator, lines: List([]const u8)) !List(aoc.Direction) {
    var directions = List(aoc.Direction).init(allocator);
    for (lines.items) |line| {
        for (line) |ch| {
            try directions.append(aoc.Direction.init(ch).?);
        }
    }
    return directions;
}

fn solve(allocator: Allocator, lines: List([]const u8), wide: bool, directions: List(aoc.Direction)) !i64 {
    var warehouse = try Warehouse.init(allocator, lines, wide);
    for (directions.items) |direction| {
        try warehouse.go(direction);
    }
    return warehouse.gps();
}
