const std = @import("std");
const Allocator = std.mem.Allocator;
const List = std.array_list.Managed;

const aoc = @import("aoc");
const answer = aoc.answer;

const Equation = struct {
    allocator: Allocator,
    target: usize,
    values: List(usize),

    fn init(allocator: Allocator, line: []const u8) !Equation {
        var it = std.mem.splitSequence(u8, line, ": ");
        const target = try aoc.util.decimal(usize, it.next().?);
        var values = List(usize).init(allocator);
        var values_it = std.mem.splitScalar(u8, it.next().?, ' ');
        while (values_it.next()) |value| {
            try values.append(try aoc.util.decimal(usize, value));
        }
        return .{
            .allocator = allocator,
            .target = target,
            .values = values,
        };
    }

    fn valid(self: Equation, concat: bool) !bool {
        var values = List(usize).init(self.allocator);
        defer values.deinit();
        try values.append(self.values.items[0]);
        for (1..self.values.items.len) |i| {
            const value = self.values.items[i];
            for (0..values.items.len) |j| {
                const current = values.items[j];
                values.items[j] = current + value;
                const multiplied = current * value;
                if (multiplied <= self.target) {
                    try values.append(multiplied);
                }
                if (concat) {
                    const digits = std.math.log10(value) + 1;
                    const concated = current * std.math.pow(usize, 10, digits) + value;
                    if (concated <= self.target) {
                        try values.append(concated);
                    }
                }
            }
        }
        return std.mem.containsAtLeast(usize, values.items, 1, &.{self.target});
    }
};

pub fn main(init: std.process.Init) !void {
    try answer.timer(init, solution);
}

fn solution(init: std.process.Init) !void {
    const equations = try aoc.Reader.init(init).lines(Equation, Equation.init);
    answer.part1(init.io, usize, 1289579105366, try calibration(equations, false));
    answer.part2(init.io, usize, 92148721834692, try calibration(equations, true));
}

fn calibration(equations: List(Equation), concat: bool) !usize {
    var result: usize = 0;
    for (equations.items) |equation| {
        result += if (try equation.valid(concat)) equation.target else 0;
    }
    return result;
}
