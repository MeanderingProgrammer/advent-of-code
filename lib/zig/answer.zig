const std = @import("std");

pub fn timer(init: std.process.Init, solution: fn (std.process.Init) anyerror!void) !void {
    const start = std.Io.Clock.awake.now(init.io);
    try solution(init);
    const elapsed = start.untilNow(init.io, .awake);
    try write(init.io, "Runtime (ns): {}\n", .{elapsed.toNanoseconds()});
}

pub fn part1(io: std.Io, comptime T: type, expected: T, actual: T) void {
    part(io, 1, T, expected, actual);
}

pub fn part2(io: std.Io, comptime T: type, expected: T, actual: T) void {
    part(io, 2, T, expected, actual);
}

fn part(io: std.Io, n: usize, comptime T: type, expected: T, actual: T) void {
    const fmt = comptime switch (@typeInfo(T)) {
        .pointer => "{s}",
        else => "{any}",
    };
    const equal = switch (@typeInfo(T)) {
        .pointer => std.mem.eql(u8, expected, actual),
        else => expected == actual,
    };
    if (!equal) {
        const format = "Part {d}: expected " ++ fmt ++ " got " ++ fmt;
        std.debug.panic(format, .{ n, expected, actual });
    }
    const format = "Part {d}: " ++ fmt ++ "\n";
    write(io, format, .{ n, actual }) catch {};
}

fn write(io: std.Io, comptime format: []const u8, args: anytype) !void {
    var buffer: [64]u8 = undefined;
    var writer = std.Io.File.stdout().writer(io, &buffer);
    const stdout = &writer.interface;
    try stdout.print(format, args);
    try stdout.flush();
}
