# SPDX-FileCopyrightText: MailCraft contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Summarize the precise set of added/changed Rust lines covered by a hosted LCOV run.
require "json"
require "open3"
require "set"

abort "Usage: ruby coverage.rb LCOV BASE_REVISION COVERAGE_REVISION" unless ARGV.length == 3
lcov, base, revision = ARGV

def git(*args)
  text, status = Open3.capture2("git", *args)
  abort "git #{args.first} failed" unless status.success?
  text
end

base = git("merge-base", "--", base, revision).strip
revision = git("rev-parse", "--verify", "#{revision}^{commit}").strip
changed = {}
path = nil
git("diff", "--no-ext-diff", "--no-color", "--no-renames", "--unified=0", base, revision, "--", "*.rs").each_line do |line|
  if line.start_with?("+++ ")
    path = line.delete_prefix("+++ b/").strip
  elsif (hunk = line.match(/^@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@/))
    start = Integer(hunk[1])
    count = Integer(hunk[2] || 1)
    next if count.zero?
    (changed[path] ||= Set.new).merge(start...(start + count))
  end
end

def ranges(numbers)
  numbers.sort.chunk_while { |a, b| a + 1 == b }.map { |group| group.size == 1 ? group.first.to_s : "#{group.first}-#{group.last}" }
end

totals = Hash.new(0)
covered = Hash.new { |hash, file| hash[file] = {} }
branches = Hash.new { |hash, file| hash[file] = {} }
File.foreach(lcov) do |line|
  if line.start_with?("SF:")
    # llvm-cov reports absolute checkout paths on the runner; Git supplies repository-relative paths.
    path = line.delete_prefix("SF:").strip.tr("\\", "/").match(%r{(?:^|/)((?:crates|apps|xtask)/.*\.rs)$})&.[](1)
    covered[path] if changed.key?(path)
  elsif line.start_with?("DA:") && changed.key?(path)
    position, hits = line.delete_prefix("DA:").split(",", 3).map(&:to_i)
    covered[path][position] = covered[path].fetch(position, 0) + hits if changed[path].include?(position)
  elsif line.start_with?("BRDA:") && changed.key?(path)
    position, block, arm, taken = line.delete_prefix("BRDA:").strip.split(",", 4)
    if changed[path].include?(position.to_i)
      key = [position.to_i, block, arm]
      branches[path][key] = branches[path].fetch(key, 0) + taken.to_i
    end
  elsif (entry = line.match(/^(LF|LH|FNF|FNH|BRF|BRH):(\d+)/))
    totals[entry[1]] += Integer(entry[2])
  end
end
abort "LCOV contains no measured lines" if totals["LF"].zero?

rows = changed.map do |file, added|
  present = covered.key?(file)
  lines = covered.fetch(file, {})
  missed = lines.select { |_, hits| hits.zero? }.keys
  arms = branches.fetch(file, {})
  { file: file, measured_branches: arms.size, hit_branches: arms.count { |_, hits| hits.positive? },
    missed_branch_lines: ranges(arms.select { |_, hits| hits.zero? }.keys.map(&:first).uniq),
    present_in_lcov: present, changed: added.size, measured: lines.size,
    hit: lines.size - missed.size, unmapped: added.size - lines.size, missed_lines: ranges(missed) }
end
puts JSON.pretty_generate({
  revision: revision, base: base,
  workspace: { measured_lines: totals["LF"], hit_lines: totals["LH"], measured_functions: totals["FNF"],
               hit_functions: totals["FNH"], measured_branches: totals["BRF"], hit_branches: totals["BRH"] },
  changed_rust: %i[changed measured hit unmapped measured_branches hit_branches].to_h { |key| [key, rows.sum { |row| row[key] }] },
  files: rows
})
