#!/usr/bin/env php
<?php

/**
 * Reproducible data generator for laravel-rust-addressing-core.
 *
 * Reads the lockfile-pinned commerceguys/addressing v2.4.0 package from
 * conformance/php/vendor/commerceguys/addressing (commit
 * 164051e14fde8e2805096035c83964f36af22e62) and writes deterministic
 * gzip-compressed JSON tables plus PROVENANCE.json into
 * crates/laravel-rust-addressing-core/data/.
 */

declare(strict_types=1);

$root = dirname(__DIR__);
$vendorAutoload = $root . '/conformance/php/vendor/autoload.php';
$upstreamDir = $root . '/conformance/php/vendor/commerceguys/addressing';

if (! is_file($vendorAutoload) || ! is_dir($upstreamDir)) {
    fwrite(STDERR, "Run `composer install` in conformance/php/ first.\n");
    exit(1);
}

require $vendorAutoload;

use CommerceGuys\Addressing\AddressFormat\AddressFormatRepository;
use CommerceGuys\Addressing\Country\CountryRepository;
use CommerceGuys\Addressing\Subdivision\SubdivisionUpdater;

$outDir = $root . '/crates/laravel-rust-addressing-core/data';
if (! is_dir($outDir)) {
    mkdir($outDir, 0775, true);
}

function deterministicGzip(string $json): string
{
    $gz = gzencode($json, 9);
    if ($gz === false) {
        throw new RuntimeException('gzencode failed');
    }
    // Zero out MTIME (bytes 4..7) and fix OS byte (byte 9 = 0x03 Unix) for byte-identical output.
    $gz[4] = "\x00";
    $gz[5] = "\x00";
    $gz[6] = "\x00";
    $gz[7] = "\x00";
    $gz[9] = "\x03";
    return $gz;
}

function writeGzipJson(string $path, mixed $data): array
{
    $json = json_encode($data, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR);
    $gz = deterministicGzip($json);
    file_put_contents($path, $gz);
    return [
        'file' => basename($path),
        'bytes_gz' => strlen($gz),
        'bytes_json' => strlen($json),
        'sha256_gz' => hash('sha256', $gz),
        'sha256_json' => hash('sha256', $json),
    ];
}

// -------------------------------------------------------------------------
// 1. Countries: base definitions + per-country timezones + 148 locale lists
// -------------------------------------------------------------------------
$countryRepo = new CountryRepository();
$getBaseDefs = (new ReflectionMethod(CountryRepository::class, 'getBaseDefinitions'))->getClosure($countryRepo);
$baseDefs = $getBaseDefs();
ksort($baseDefs);

$countriesBase = [];
foreach ($baseDefs as $code => $tuple) {
    $tz = DateTimeZone::listIdentifiers(DateTimeZone::PER_COUNTRY, (string) $code);
    $countriesBase[(string) $code] = [
        'alpha3' => $tuple[0],
        'numeric' => $tuple[1],
        'currency' => $tuple[2],
        'timezones' => $tz === false ? [] : array_values($tz),
    ];
}

$countryFiles = glob($upstreamDir . '/resources/country/*.json');
sort($countryFiles);
$locales = [];
foreach ($countryFiles as $file) {
    $locale = basename($file, '.json');
    $decoded = json_decode(file_get_contents($file), true, 512, JSON_THROW_ON_ERROR);
    // Preserve exact CLDR collation order as [code, name] pairs.
    $entries = [];
    foreach ($decoded as $code => $name) {
        $entries[] = [(string) $code, (string) $name];
    }
    $locales[$locale] = $entries;
}
ksort($locales);

$countriesInfo = writeGzipJson($outDir . '/countries.json.gz', [
    'base' => $countriesBase,
    'locales' => $locales,
]);

// -------------------------------------------------------------------------
// 2. Address formats (all raw definitions including ZZ generic defaults)
// -------------------------------------------------------------------------
$formatRepo = new AddressFormatRepository();
$getFormatDefs = (new ReflectionMethod(AddressFormatRepository::class, 'getDefinitions'))->getClosure($formatRepo);
$formatDefs = $getFormatDefs();
ksort($formatDefs);

$formatsInfo = writeGzipJson($outDir . '/address_formats.json.gz', $formatDefs);

// -------------------------------------------------------------------------
// 3. Subdivisions (all 549 files keyed by canonical parent path joined by "|")
// -------------------------------------------------------------------------
$subFiles = glob($upstreamDir . '/resources/subdivision/*.json');
sort($subFiles);
$subdivisionGroups = [];
foreach ($subFiles as $file) {
    $decoded = json_decode(file_get_contents($file), true, 512, JSON_THROW_ON_ERROR);
    $countryCode = (string) $decoded['country_code'];
    $parents = isset($decoded['parents']) ? array_map('strval', $decoded['parents']) : [$countryCode];
    $key = implode('|', $parents);

    $entries = [];
    foreach ($decoded['subdivisions'] as $id => $sub) {
        $entry = [
            'id' => (string) $id,
        ];
        if (isset($sub['name'])) {
            $entry['name'] = (string) $sub['name'];
        }
        if (isset($sub['local_name'])) {
            $entry['local_name'] = (string) $sub['local_name'];
        }
        if (isset($sub['code'])) {
            $entry['code'] = (string) $sub['code'];
        }
        if (isset($sub['local_code'])) {
            $entry['local_code'] = (string) $sub['local_code'];
        }
        if (isset($sub['postal_code_pattern'])) {
            $entry['postal_code_pattern'] = (string) $sub['postal_code_pattern'];
        }
        if (! empty($sub['has_children'])) {
            $entry['has_children'] = true;
        }
        $entries[] = $entry;
    }

    $group = [
        'country_code' => $countryCode,
        'parents' => $parents,
        'subdivisions' => $entries,
    ];
    if (isset($decoded['locale'])) {
        $group['locale'] = (string) $decoded['locale'];
    }
    $subdivisionGroups[$key] = $group;
}
ksort($subdivisionGroups);

$subdivisionsInfo = writeGzipJson($outDir . '/subdivisions.json.gz', $subdivisionGroups);

// -------------------------------------------------------------------------
// 4. SubdivisionUpdater update map
// -------------------------------------------------------------------------
$updateMap = SubdivisionUpdater::getUpdateMap();
ksort($updateMap);
$updatesInfo = writeGzipJson($outDir . '/subdivision_updates.json.gz', $updateMap);

// -------------------------------------------------------------------------
// 5. Provenance metadata
// -------------------------------------------------------------------------
$tzdataVersion = timezone_version_get();
if ($tzdataVersion === '0.system' && is_file('/usr/share/zoneinfo/tzdata.zi')) {
    $firstLine = fgets(fopen('/usr/share/zoneinfo/tzdata.zi', 'r'));
    if (is_string($firstLine) && preg_match('/^#\s*version\s+(\S+)/', trim($firstLine), $m)) {
        $tzdataVersion = $m[1];
    }
}

$provenance = [
    'generator' => 'scripts/generate-data.php',
    'php' => PHP_VERSION,
    'upstream' => [
        'package' => 'commerceguys/addressing',
        'version' => '2.4.0',
        'commit' => '164051e14fde8e2805096035c83964f36af22e62',
        'url' => 'https://github.com/commerceguys/addressing',
        'license' => 'MIT',
    ],
    'datasets' => [
        'countries' => [
            'source' => 'Unicode CLDR v48 via commerceguys/addressing v2.4.0',
            'license' => 'Unicode-3.0',
            'timezones_source' => 'IANA Time Zone Database via PHP ' . PHP_VERSION,
            'timezones_tzdata' => $tzdataVersion,
            'timezones_license' => 'Public Domain',
            'country_count' => count($countriesBase),
            'locale_count' => count($locales),
            'artifact' => $countriesInfo,
        ],
        'address_formats' => [
            'source' => 'Google Address Data Service via commerceguys/addressing v2.4.0',
            'license' => 'CC-BY-4.0',
            'format_count' => count($formatDefs),
            'artifact' => $formatsInfo,
        ],
        'subdivisions' => [
            'source' => 'Google Address Data Service via commerceguys/addressing v2.4.0',
            'license' => 'CC-BY-4.0',
            'group_count' => count($subdivisionGroups),
            'artifact' => $subdivisionsInfo,
        ],
        'subdivision_updates' => [
            'source' => 'commerceguys/addressing v2.4.0 SubdivisionUpdater',
            'license' => 'MIT',
            'country_count' => count($updateMap),
            'artifact' => $updatesInfo,
        ],
    ],
];

file_put_contents(
    $outDir . '/PROVENANCE.json',
    json_encode($provenance, JSON_PRETTY_PRINT | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR) . "\n"
);

printf(
    "Generated embedded data: countries=%d locales=%d formats=%d subdivision_groups=%d update_countries=%d total_gz=%d bytes\n",
    count($countriesBase),
    count($locales),
    count($formatDefs),
    count($subdivisionGroups),
    count($updateMap),
    $countriesInfo['bytes_gz'] + $formatsInfo['bytes_gz'] + $subdivisionsInfo['bytes_gz'] + $updatesInfo['bytes_gz']
);
