const std = @import("std");

const color = @import("color.zig");
const Color = color.Color;

pub fn main(init: std.process.Init) !void {
    const allocator = init.gpa;
    const inputFile = "input.txt";

    const inputStr = try std.Io.Dir.cwd().readFileAlloc(init.io, inputFile, allocator, .unlimited);
    defer allocator.free(inputStr);

    var steps = color.countTotalStepsFromString(inputStr);

    std.debug.print("Steps for ", .{});
    if (inputStr.len <= 10) {
        std.debug.print("'{s}': {d}\n", .{ inputStr, steps });
    } else {
        std.debug.print("'{s}...': {d}\n", .{ inputStr[0..10], steps });
    }

    const newStr = try color.getMaxStepsString(allocator, inputStr);
    defer allocator.free(newStr);
    steps = color.countTotalStepsFromString(newStr);

    std.debug.print("Maximal steps for reordered ", .{});
    if (newStr.len <= 10) {
        std.debug.print("'{s}': {d}\n", .{ inputStr, steps });
    } else {
        std.debug.print("'{s}...': {d}\n", .{ inputStr[0..10], steps });
    }
}
