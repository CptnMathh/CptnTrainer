#!/usr/bin/env ruby
# CptnTrainer - a standalone in-game trainer
# Copyright (C) 2025-2026 CptnMath
# License: GNU Affero General Public License v3 with additional terms.
# Attribution is mandatory; see CptnTrainer-src/LICENSE.
#
# Restores the clone's omitted assets from the author's matching release.
# The downloaded executable is inspected as data, never run.
require 'digest'
require 'fileutils'
require 'json'
require 'tempfile'
require 'zlib'

root = File.expand_path('..', __dir__)
source = ARGV.fetch(0, File.join(root, 'target/winmac-assets/CptnTrainer-Injector.exe'))
expected = '44c39fa6bef43cbcedfabb8bc14ee93401fc4bdb59b7acbceb3a1967675afb27'
if ARGV.empty? && !File.exist?(source)
  FileUtils.mkdir_p(File.dirname(source))
  url = 'https://github.com/CptnMathh/CptnTrainer/releases/download/Release-v3.4.3/CptnTrainer-Injector.exe'
  puts 'Downloading the matching upstream release for asset recovery; it will not be executed.'
  Tempfile.create(['CptnTrainer-', '.download'], File.dirname(source)) do |download|
    abort 'Could not download the upstream asset source' unless
      system('curl', '--fail', '--location', '--retry', '2', '--output', download.path, url)
    abort 'Downloaded upstream asset source failed SHA-256 verification' unless
      Digest::SHA256.file(download.path).hexdigest == expected
    File.rename(download.path, source)
  end
end
abort "Missing upstream asset source: #{source}" unless File.file?(source)
b = File.binread(source)
abort 'Expected the unmodified upstream Release-v3.4.3 injector' unless Digest::SHA256.hexdigest(b) == expected
menu = File.join(root, 'CptnTrainer-src/Trainer src/CptnTrainer-menu')
notice = "// CptnTrainer - Copyright (C) 2025-2026 CptnMath\n" \
         "// GNU Affero General Public License v3 with additional terms; see LICENSE.\n" \
         "// Restored from the matching upstream release; retain attribution.\n"
write = lambda do |path, data|
  target = File.join(menu, path)
  if File.exist?(target)
    abort "Refusing to replace different existing asset: #{target}" unless File.binread(target) == data.b
  else
    FileUtils.mkdir_p(File.dirname(target))
    File.binwrite(target, data)
  end
  puts "#{path}: #{data.bytesize} bytes"
end

at = b.index("CPV1" + [695].pack('V')) or abort 'Preview catalog not found'
start = at
at += 8
695.times do
  len = b.getbyte(at)
  key = b.byteslice(at + 1, len)
  abort 'Invalid preview key' unless key.start_with?('gm.weapon_', 'people.model_', 'spawn.model.')
  width, height, length = b.byteslice(at + 1 + len, 8).unpack('vvV')
  at += 1 + len + 8
  pixels = Zlib::Inflate.inflate(b.byteslice(at, length))
  abort 'Invalid preview dimensions' unless pixels.bytesize == width * height * 4
  at += length
end
write.call('src/previews.bin', b.byteslice(start, at - start))

categories = [
  'Player & Protagonists', 'Big Head', 'Story Characters', 'Police & Law', 'Gangs',
  'Ambient Female', 'Ambient Male', 'Service & Workers', 'Mission & Other',
  'Amphibians', 'Birds', 'Crustaceans', 'Fish', 'Reptiles', 'Mammals', 'Insects'
]
rows = b.scan(/^(?:#{categories.map { |c| Regexp.escape(c) }.join('|')})\|[a-z0-9_]+\r?$/)
abort 'Incomplete ped catalog' unless rows.size == 2496 && rows.uniq.size == 2496
write.call('src/data/peds.txt', notice.gsub('//', '#') + rows.join("\n") + "\n")
models = rows.map { |r| r.strip.split('|').last }.to_h { |m| [m, true] }

groups = []
b.to_enum(:scan, /(?:^|\n)\{"name":[^{}\n\x00]*\},?/).each do
  m = Regexp.last_match
  groups << [] if groups.empty? || m.begin(0) - groups.last.last[1] > 2
  groups.last << [m.begin(0), m.end(0), m[0].strip]
end
counts = [479, 108, 28, 6, 28]
abort 'Unexpected teleport catalogs' unless groups.map(&:size) == counts
%w[card wand uniquevehicle easyvicecityshop eastereggs].zip(groups).each do |name, group|
  group.each do |row|
    spot = JSON.parse(row[2].sub(/,\z/, ''))
    abort "Invalid #{name} coordinate" unless %w[x y z].all? { |axis| spot[axis].is_a?(Numeric) && spot[axis].finite? }
  end
  write.call("data/#{name}.txt", notice + group.map(&:last).join("\n") + "\n")
end

dll = 514421
pe = dll + b.byteslice(dll + 60, 4).unpack1('V')
abort 'Embedded DLL signature mismatch' unless b.byteslice(pe, 4) == "PE\0\0"
optional = pe + 24
base = b.byteslice(optional + 24, 8).unpack1('Q<')
sections_at = optional + b.byteslice(pe + 20, 2).unpack1('v')
sections = b.byteslice(pe + 6, 2).unpack1('v').times.map do |i|
  b.byteslice(sections_at + i * 40, 40).unpack('a8V8')
end
text = lambda do |ptr, len|
  next unless (1..128).cover?(len)
  section = sections.find { |s| ptr >= base + s[2] && ptr + len <= base + s[2] + s[3] }
  next unless section
  value = b.byteslice(dll + section[4] + ptr - base - section[2], len).dup.force_encoding('UTF-8')
  value if value.valid_encoding? && !value.match?(/[[:cntrl:]]/)
end
data = sections.find { |s| s[0].delete("\0") == '.rdata' }
names = {}
(0..data[3] - 32).step(8) do |i|
  p1, l1, p2, l2 = b.byteslice(dll + data[4] + i, 32).unpack('Q<4')
  next unless (1..80).cover?(l1) && (1..128).cover?(l2)
  model = text.call(p1, l1)
  next unless models[model]
  label = text.call(p2, l2)
  next unless label && label.match?(/\A[[:alpha:]]/) && !models[label]
  abort "Conflicting labels for #{model}" if names.key?(model) && names[model] != label
  names[model] = label
end
abort 'NPC display-name table not found' if names.empty?
write.call('src/npc_display.inc', notice + "pub const NPC_DISPLAY: &[(&str, &str)] = &[\n" +
  names.sort.map { |model, label| "    (#{JSON.generate(model)}, #{JSON.generate(label)})," }.join("\n") + "\n];\n")
puts "Recovered 695 previews, 2496 models, #{names.size} display names and 649 teleport points."
