const std = @import("std");

const aoc = @import("aoc");
const answer = aoc.answer;

pub fn main(init: std.process.Init) !void {
    try answer.timer(init, solution);
}

fn solution(init: std.process.Init) !void {
    const data = try aoc.Reader.init(init).stringLines();
    std.debug.print("{any}\n", .{data});
    answer.part1(init.io, usize, 1, 1);
    answer.part2(init.io, usize, 1, 1);
}
