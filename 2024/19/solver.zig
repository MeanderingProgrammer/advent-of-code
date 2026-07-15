const std = @import("std");
const Allocator = std.mem.Allocator;
const List = std.array_list.Managed;
const Map = std.StringHashMap;

const aoc = @import("aoc");
const answer = aoc.answer;

const Patterns = struct {
    towels: List([]const u8),
    cache: Map(usize),

    fn init(allocator: Allocator, lines: List([]const u8)) !Patterns {
        var towels = List([]const u8).init(allocator);
        var it = std.mem.splitSequence(u8, lines.items[0], ", ");
        while (it.next()) |towel| {
            try towels.append(towel);
        }
        return .{
            .towels = towels,
            .cache = Map(usize).init(allocator),
        };
    }

    fn ways(self: *Patterns, target: []const u8) !usize {
        if (target.len == 0) {
            return 1;
        }
        if (self.cache.get(target)) |result| {
            return result;
        }
        var result: usize = 0;
        for (self.towels.items) |towel| {
            if (std.mem.eql(u8, towel, target[0..towel.len])) {
                const rest = target[towel.len..];
                result += try self.ways(rest);
            }
        }
        try self.cache.put(target, result);
        return result;
    }
};

pub fn main(init: std.process.Init) !void {
    try answer.timer(init, solution);
}

fn solution(init: std.process.Init) !void {
    const groups = try aoc.Reader.init(init).groups();
    var patterns = try Patterns.init(init.arena.allocator(), groups.items[0]);
    const targets = groups.items[1];
    answer.part1(init.io, usize, 367, try possible(&patterns, targets));
    answer.part2(init.io, usize, 724388733465031, try arrangements(&patterns, targets));
}

fn possible(patterns: *Patterns, targets: List([]const u8)) !usize {
    var result: usize = 0;
    for (targets.items) |target| {
        result += if (try patterns.ways(target) > 0) 1 else 0;
    }
    return result;
}

fn arrangements(patterns: *Patterns, targets: List([]const u8)) !usize {
    var result: usize = 0;
    for (targets.items) |target| {
        result += try patterns.ways(target);
    }
    return result;
}
