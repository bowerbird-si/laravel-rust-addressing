#!/usr/bin/env sh
# Regenerates conformance/fixtures from commerceguys/addressing v2.4.0 and
# galahad/laravel-addressing 4.0.0. Run through `scripts/kit parity regenerate`,
# which uses the PHP 8.5 image pinned in parity.toml.
set -eu

ROOT="$(cd "$(dirname "$0")/.." && pwd)"

cd "$ROOT/conformance/php"
composer install --no-interaction --no-progress --quiet
php generate.php

cd "$ROOT/conformance/php-laravel"
composer install --no-interaction --no-progress --quiet
php generate.php

php -r '
$outDir = $argv[1];
$files = glob($outDir . "/*.json");
sort($files);
$total = 0;
foreach ($files as $file) {
    if (basename($file) === "manifest.json") {
        continue;
    }
    $decoded = json_decode(file_get_contents($file), true, 512, JSON_THROW_ON_ERROR);
    $total += count($decoded["cases"] ?? []);
}
$manifest = [
    "generator" => "conformance/generate.sh",
    "php" => PHP_VERSION,
    "packages" => [
        "commerceguys/addressing" => "2.4.0",
        "galahad/laravel-addressing" => "4.0.0",
    ],
    "upstream_commits" => [
        "commerceguys/addressing" => "164051e14fde8e2805096035c83964f36af22e62",
        "galahad/laravel-addressing" => "38292f29022bd89cc3068a048badfec48517e260",
    ],
    "format_version" => 1,
    "cases" => $total,
];
file_put_contents(
    $outDir . "/manifest.json",
    json_encode($manifest, JSON_PRETTY_PRINT | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR) . "\n"
);
echo "manifest written: {$total} cases\n";
' "$ROOT/conformance/fixtures"
