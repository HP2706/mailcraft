# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# ImageIO's unscaled BMP of the native framebuffer and the exposed rendered image bounds.
require "json"
bitmap = File.binread(ARGV.fetch(0))
raise "Expected an ImageIO bitmap" unless bitmap.start_with?("BM") && bitmap.bytesize >= 54
offset = bitmap.byteslice(10, 4).unpack1("V")
width, signed_height = bitmap.byteslice(18, 8).unpack("l<2")
bits = bitmap.byteslice(28, 2).unpack1("v")
raise "Unsupported bitmap size or format" unless width.positive? && signed_height.nonzero? && [24, 32].include?(bits)
height = signed_height.abs
stride = ((width * bits + 31) / 32) * 4
raise "Incomplete bitmap" unless bitmap.bytesize >= offset + height * stride
state = JSON.parse(File.read(ARGV.fetch(1)))
vw, vh = state.fetch("window")
left, top, sw, sh = state.fetch("rect")
raise "Invalid window/image geometry" unless [vw,vh,sw,sh].all?(&:positive?)
samples = {"blue" => [0.25, 0.50], "orange" => [0.53, 0.50], "paper" => [0.09, 0.10]}.transform_values do |fx, fy|
  x = ((left + fx * sw) * width / vw).floor
  y = ((top + fy * sh) * height / vh).floor
  raise "Rendered page is clipped" unless x.between?(0,width-1) && y.between?(0,height-1)
  row = signed_height.positive? ? height - 1 - y : y
  bitmap.byteslice(offset + row * stride + x * (bits / 8), 3).bytes.reverse
end
blue, orange, paper = samples.values_at("blue", "orange", "paper")
passed = blue[2] > blue[1] + 35 && blue[1] > blue[0] + 25 &&
         orange[0] > orange[1] + 35 && orange[1] > orange[2] + 45 &&
         paper.min >= 210 && paper.max - paper.min <= 15
puts JSON.pretty_generate({passed: passed, colors: samples, pixel_size: [width,height], image_rect: state.fetch("rect")})
exit(passed ? 0 : 1)
