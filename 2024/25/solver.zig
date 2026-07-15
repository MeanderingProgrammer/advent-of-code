const std = @import("std");
const Allocator = std.mem.Allocator;
const List = std.array_list.Managed;

const aoc = @import("aoc");
const answer = aoc.answer;

const Version = enum {
    Lock,
    Key,

    fn init(lines: List([]const u8)) !Version {
        if (all(lines, 5, 0)) {
            return Version.Lock;
        } else if (all(lines, 5, 6)) {
            return Version.Key;
        } else {
            return error.InvalidVersion;
        }
    }

    fn all(lines: List([]const u8), width: usize, y: usize) bool {
        for (0..width) |x| {
            if (lines.items[y][x] != '#') {
                return false;
            }
        }
        return true;
    }
};

const Schematic = struct {
    version: Version,
    values: [5]usize,

    fn init(lines: List([]const u8)) !Schematic {
        const version = try Version.init(lines);
        var values = [5]usize{ 0, 0, 0, 0, 0 };
        for (0..5) |x| {
            values[x] = gap(lines, x).?;
        }
        return .{
            .version = version,
            .values = values,
        };
    }

    fn gap(lines: List([]const u8), x: usize) ?usize {
        for (1..7) |y| {
            if (lines.items[y - 1][x] != lines.items[y][x]) {
                return y;
            }
        }
        return null;
    }
};

pub fn main(init: std.process.Init) !void {
    try answer.timer(init, solution);
}

fn solution(init: std.process.Init) !void {
    const groups = try aoc.Reader.init(init).groups();
    answer.part1(init.io, usize, 3439, try solve(init.arena.allocator(), groups));
}

fn solve(allocator: Allocator, groups: List(List([]const u8))) !usize {
    var keys = List([5]usize).init(allocator);
    var locks = List([5]usize).init(allocator);
    for (groups.items) |lines| {
        const schematic = try Schematic.init(lines);
        switch (schematic.version) {
            Version.Key => try keys.append(schematic.values),
            Version.Lock => try locks.append(schematic.values),
        }
    }

    var result: usize = 0;
    for (locks.items) |lock| {
        for (keys.items) |key| {
            const does_fit = fits(lock, key);
            result += if (does_fit) 1 else 0;
        }
    }
    return result;
}

fn fits(lock: [5]usize, key: [5]usize) bool {
    for (0..5) |x| {
        if (lock[x] > key[x]) {
            return false;
        }
    }
    return true;
}
