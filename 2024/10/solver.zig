const std = @import("std");
const Allocator = std.mem.Allocator;
const List = std.array_list.Managed;

const aoc = @import("aoc");
const answer = aoc.answer;

const Info = struct {
    score: usize,
    rating: usize,
};

pub fn main(init: std.process.Init) !void {
    try answer.timer(init, solution);
}

fn solution(init: std.process.Init) !void {
    const grid = try aoc.Reader.init(init).grid();
    const heads = try grid.getValues('0');
    var info = Info{ .score = 0, .rating = 0 };
    for (heads.items) |head| {
        const head_info = try process(init.arena.allocator(), grid, head);
        info.score += head_info.score;
        info.rating += head_info.rating;
    }
    answer.part1(init.io, usize, 717, info.score);
    answer.part2(init.io, usize, 1686, info.rating);
}

fn process(allocator: Allocator, grid: aoc.Grid(u8), head: aoc.Point) !Info {
    var seen = aoc.Grid(usize).init(allocator);
    var queue = List(aoc.Point).init(allocator);
    try queue.append(head);
    while (queue.items.len > 0) {
        const point = queue.pop().?;
        const count = seen.get(point) orelse 0;
        try seen.put(point, count + 1);
        const value = grid.get(point).?;
        for (point.neighbors()) |next_point| {
            if (grid.get(next_point)) |next_value| {
                if ((value + 1) == next_value) {
                    try queue.append(next_point);
                }
            }
        }
    }
    var info = Info{ .score = 0, .rating = 0 };
    var it = seen.iterator();
    while (it.next()) |entry| {
        const point = entry.key_ptr.*;
        if (grid.get(point).? == '9') {
            info.score += 1;
            info.rating += entry.value_ptr.*;
        }
    }
    return info;
}
