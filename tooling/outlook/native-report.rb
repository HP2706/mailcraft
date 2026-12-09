#!/usr/bin/env ruby
# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
require "json"
require "open3"

abort "Usage: native-report.rb OUTLOOK_CAPTURE MAILCRAFT_CAPTURE NEW_REPORT_DIR" unless ARGV.length == 3
reference, candidate, output = ARGV.map { |path| File.expand_path(path) }
abort "Expected the installed Outlook build" unless File.read(File.join(reference, "version.txt")).strip == "16.115.1 (16.115.26111533)"
Dir.mkdir(output)

def document(path)
  JSON.parse(File.read(path)) if File.file?(path)
end

def png_size(path)
  return unless File.file?(path)
  header = File.binread(path, 24)
  header[16, 8].unpack("NN") if header.start_with?("\x89PNG\r\n\x1a\n".b) && header[12, 4] == "IHDR"
end

def geometry(metadata, path)
  return unless metadata && metadata["status"] == "captured"
  pixels = png_size(path)
  return unless pixels && pixels == metadata.fetch("pixels").values_at("width", "height")
  {points: metadata.fetch("bounds").values_at("Width", "Height"), pixels: pixels, scale: metadata.fetch("backingScale")}
end

windows = Dir.glob(File.join(reference, "settings-*-capture.json")).sort.map do |file|
  base = File.basename(file, "-capture.json")
  match = /\Asettings-(.+)-(dark|light)\z/.match(base) || abort("Unknown reference #{base}")
  slug, appearance = match.captures
  page = {"notifications-sounds"=>"notifications", "viewing"=>"calendar"}.fetch(slug, slug)
  scene = "settings-#{appearance}-#{page}"
  before = File.join(reference, "#{base}.png")
  after = File.join(candidate, "#{scene}.window.png")
  vendor = document(file)
  actual = document(File.join(candidate, "#{scene}.windows.json"))
  expected_title = document(File.join(reference, "#{base}.json"))&.fetch("windows")&.find { |w| w["id"] == vendor["windowID"] }&.fetch("title")
  pair = {id: scene, expected_title: expected_title, candidate_title: actual && actual["requestedTitle"],
          reference: geometry(vendor, before), candidate: geometry(actual, after)}
  if !pair[:reference] || !pair[:candidate]
    pair[:status] = "missing_capture"
  elsif pair[:reference] != pair[:candidate]
    pair[:status] = "different_geometry"
  elsif expected_title.nil? || expected_title != pair[:candidate_title]
    pair[:status] = "different_title"
  else
    metrics, ok = Open3.capture2("bash", File.join(__dir__, "check.sh"), "pixels", before, after, File.join(output, "#{scene}.diff.png"))
    abort "Pixel comparison failed for #{scene}" unless ok.success?
    pair[:pixels] = JSON.parse(metrics)
    pair[:status] = pair[:pixels]["identical_rgb"] ? "identical" : "different_pixels"
  end
  pair
end
abort "No Settings windows in reference" if windows.empty?

# Preserve array order, separators, shortcuts, enabled/marked states and nested items.
# Report each native menu in full so differences can be inspected without re-running Outlook.
actual_menus = document(File.join(candidate, "menu-bar.json"))
menus = %w[light dark].to_h do |appearance|
  vendor = document(File.join(reference, "menu-bar-#{appearance}.json")).fetch("menus")
  actual = actual_menus && actual_menus.fetch("menus")
  rows = [vendor.length, actual&.length.to_i].max.times.map do |i|
    expected = vendor[i]&.slice("label", "opened", "items")
    observed = actual && actual[i]&.slice("label", "opened", "items")
    {index: i, reference: expected, candidate: observed, matches: !!(expected && observed && expected["opened"] && expected == observed)}
  end
  [appearance, rows]
end
report = {build: "16.115.26111533", windows: windows, menus: menus}
File.write(File.join(output, "report.json"), JSON.pretty_generate(report) + "\n")
puts JSON.generate(windows: windows.group_by { |row| row[:status] }.transform_values(&:length),
                   matching_menus: menus.transform_values { |rows| rows.count { |row| row[:matches] } })
