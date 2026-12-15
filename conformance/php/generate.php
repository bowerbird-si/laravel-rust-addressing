<?php

/**
 * The PHP oracle for commerceguys/addressing v2.4.0 conformance fixtures.
 *
 * Runs commerceguys/addressing 2.4.0 directly and writes deterministic JSON fixtures
 * to conformance/fixtures/. Never edit generated fixtures by hand.
 */

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use CommerceGuys\Addressing\Address;
use CommerceGuys\Addressing\AddressFormat\AddressField;
use CommerceGuys\Addressing\AddressFormat\AddressFormatHelper;
use CommerceGuys\Addressing\AddressFormat\AddressFormatRepository;
use CommerceGuys\Addressing\AddressFormat\FieldOverride;
use CommerceGuys\Addressing\AddressFormat\FieldOverrides;
use CommerceGuys\Addressing\Country\CountryRepository;
use CommerceGuys\Addressing\Formatter\DefaultFormatter;
use CommerceGuys\Addressing\Formatter\PostalLabelFormatter;
use CommerceGuys\Addressing\Locale;
use CommerceGuys\Addressing\PostalCodeHelper;
use CommerceGuys\Addressing\Subdivision\SubdivisionRepository;
use CommerceGuys\Addressing\Subdivision\SubdivisionUpdater;
use CommerceGuys\Addressing\Validator\Constraints\AddressFormatConstraint;
use CommerceGuys\Addressing\Validator\Constraints\CountryConstraint;
use CommerceGuys\Addressing\Zone\Zone;
use Composer\InstalledVersions;
use Symfony\Component\Validator\Validation;

$outDir = dirname(__DIR__) . '/fixtures';
if (! is_dir($outDir)) {
    mkdir($outDir, 0775, true);
}

function encodeJson(mixed $value): string
{
    return json_encode($value, JSON_PRETTY_PRINT | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR) . "\n";
}

function writeJson(string $name, mixed $data): void
{
    global $outDir;
    file_put_contents("{$outDir}/{$name}", encodeJson($data));
}

function pairs(array $map): array
{
    $out = [];
    foreach ($map as $k => $v) {
        $out[] = [(string) $k, $v];
    }
    return $out;
}

function outcome(callable $fn): array
{
    try {
        return ['ok' => true, 'value' => $fn()];
    } catch (Throwable $e) {
        return [
            'ok' => false,
            'exception' => $e::class,
            'message' => $e->getMessage(),
        ];
    }
}

function makeAddress(array $fields): Address
{
    $a = new Address();
    if (isset($fields['country_code'])) {
        $a = $a->withCountryCode($fields['country_code']);
    }
    if (isset($fields['administrative_area'])) {
        $a = $a->withAdministrativeArea($fields['administrative_area']);
    }
    if (isset($fields['locality'])) {
        $a = $a->withLocality($fields['locality']);
    }
    if (isset($fields['dependent_locality'])) {
        $a = $a->withDependentLocality($fields['dependent_locality']);
    }
    if (isset($fields['postal_code'])) {
        $a = $a->withPostalCode($fields['postal_code']);
    }
    if (isset($fields['sorting_code'])) {
        $a = $a->withSortingCode($fields['sorting_code']);
    }
    if (isset($fields['address_line1'])) {
        $a = $a->withAddressLine1($fields['address_line1']);
    }
    if (isset($fields['address_line2'])) {
        $a = $a->withAddressLine2($fields['address_line2']);
    }
    if (isset($fields['address_line3'])) {
        $a = $a->withAddressLine3($fields['address_line3']);
    }
    if (isset($fields['organization'])) {
        $a = $a->withOrganization($fields['organization']);
    }
    if (isset($fields['given_name'])) {
        $a = $a->withGivenName($fields['given_name']);
    }
    if (isset($fields['additional_name'])) {
        $a = $a->withAdditionalName($fields['additional_name']);
    }
    if (isset($fields['family_name'])) {
        $a = $a->withFamilyName($fields['family_name']);
    }
    if (isset($fields['locale'])) {
        $a = $a->withLocale($fields['locale']);
    }
    return $a;
}

// =========================================================================
// 1. Locales
// =========================================================================
$localeCases = [];

foreach ([
    ['locale:canonicalize:empty', ''],
    ['locale:canonicalize:underscore-script', 'sr_rs_latn'],
    ['locale:canonicalize:mixed-case', 'EN_us'],
    ['locale:canonicalize:zh-hans-cn', 'zh_hans_cn'],
    ['locale:canonicalize:nl-be', 'nl_BE'],
    ['locale:canonicalize:fr-be', 'fr_be'],
    ['locale:canonicalize:es-419', 'es_419'],
] as [$id, $input]) {
    $localeCases[] = [
        'id' => $id,
        'op' => 'canonicalize',
        'input' => $input,
        'expected' => Locale::canonicalize($input),
    ];
}

foreach ([
    ['locale:alias:zh-cn', 'zh-CN'],
    ['locale:alias:zh-tw', 'zh-TW'],
    ['locale:alias:no', 'no'],
    ['locale:alias:no-no', 'no-NO'],
    ['locale:alias:sh', 'sh'],
    ['locale:alias:tl', 'tl'],
    ['locale:alias:iw-il', 'iw-IL'],
    ['locale:alias:sr-rs', 'sr-RS'],
    ['locale:alias:passthrough', 'fr-BE'],
] as [$id, $input]) {
    $localeCases[] = [
        'id' => $id,
        'op' => 'replace_alias',
        'input' => $input,
        'expected' => Locale::replaceAlias($input),
    ];
}

foreach ([
    ['locale:parent:en-gb', 'en-GB'],
    ['locale:parent:en-be', 'en-BE'],
    ['locale:parent:en-150', 'en-150'],
    ['locale:parent:es-mx', 'es-MX'],
    ['locale:parent:pt-ao', 'pt-AO'],
    ['locale:parent:hi-latn', 'hi-Latn'],
    ['locale:parent:zh-hant', 'zh-Hant'],
    ['locale:parent:zh-hant-mo', 'zh-Hant-MO'],
    ['locale:parent:nb', 'nb'],
    ['locale:parent:fr-be', 'fr-BE'],
    ['locale:parent:en', 'en'],
] as [$id, $input]) {
    $localeCases[] = [
        'id' => $id,
        'op' => 'parent',
        'input' => $input,
        'expected' => Locale::getParent($input),
    ];
}

foreach ([
    ['locale:candidates:bs-cyrl-ba', 'bs-Cyrl-BA', null],
    ['locale:candidates:sh-with-fallback', 'sh', 'en'],
    ['locale:candidates:en-be-with-fallback', 'en-BE', 'en'],
    ['locale:candidates:zh-cn-with-fallback', 'zh-CN', 'en'],
    ['locale:candidates:nl-be-with-fallback', 'nl-BE', 'en'],
    ['locale:candidates:fr-be-with-fallback', 'fr-BE', 'en'],
] as [$id, $locale, $fallback]) {
    $localeCases[] = [
        'id' => $id,
        'op' => 'candidates',
        'locale' => $locale,
        'fallback' => $fallback,
        'expected' => array_values(Locale::getCandidates($locale, $fallback)),
    ];
}

foreach ([
    ['locale:match:exact', 'en-US', 'en_us'],
    ['locale:match:different', 'en-US', 'en-GB'],
    ['locale:match:empty', '', 'en'],
] as [$id, $a, $b]) {
    $localeCases[] = [
        'id' => $id,
        'op' => 'match',
        'first' => $a,
        'second' => $b,
        'expected' => Locale::match($a, $b),
    ];
}

foreach ([
    ['locale:match-candidates:de-and-de-at', 'de', 'de-AT'],
    ['locale:match-candidates:zh-cn-and-zh-hans', 'zh-CN', 'zh-Hans'],
    ['locale:match-candidates:zh-hant-and-zh', 'zh-Hant', 'zh'],
    ['locale:match-candidates:ja-and-ja-jp', 'ja', 'ja-JP'],
    ['locale:match-candidates:en-and-fr', 'en', 'fr'],
    ['locale:match-candidates:null', null, 'en'],
] as [$id, $a, $b]) {
    $localeCases[] = [
        'id' => $id,
        'op' => 'match_candidates',
        'first' => $a,
        'second' => $b,
        'expected' => Locale::matchCandidates($a, $b),
    ];
}

$availableSample = ['de', 'de-AT', 'en', 'en-001', 'fr', 'fr-BE', 'nl', 'zh', 'zh-Hant', 'zh-Hant-HK'];
foreach ([
    ['locale:resolve:exact-fr-be', $availableSample, 'fr_be', 'en'],
    ['locale:resolve:fallback-nl-be', $availableSample, 'nl-BE', 'en'],
    ['locale:resolve:en-be-to-en-001', $availableSample, 'en-BE', 'en'],
    ['locale:resolve:zh-mo-to-zh-hant-hk', $availableSample, 'zh-MO', 'en'],
    ['locale:resolve:unknown-uses-fallback', $availableSample, 'xx-YY', 'en'],
    ['locale:resolve:unknown-no-fallback', $availableSample, 'xx-YY', null],
] as [$id, $avail, $loc, $fb]) {
    $localeCases[] = [
        'id' => $id,
        'op' => 'resolve',
        'available' => $avail,
        'locale' => $loc,
        'fallback' => $fb,
        'expected' => outcome(static fn () => Locale::resolve($avail, $loc, $fb)),
    ];
}

writeJson('locales.json', ['cases' => $localeCases]);

// =========================================================================
// 2. Countries
// =========================================================================
$countryRepo = new CountryRepository();
$countryCases = [];

foreach ([
    ['country:get:be-en', 'BE', 'en'],
    ['country:get:be-lower', 'be', 'en'],
    ['country:get:be-nl', 'BE', 'nl'],
    ['country:get:be-nl-be-fallback', 'BE', 'nl-BE'],
    ['country:get:be-fr-be', 'BE', 'fr-BE'],
    ['country:get:be-de', 'BE', 'de'],
    ['country:get:us-en', 'US', 'en'],
    ['country:get:us-fr', 'US', 'fr'],
    ['country:get:br-en', 'BR', 'en'],
    ['country:get:jp-ja', 'JP', 'ja'],
    ['country:get:cn-zh', 'CN', 'zh-CN'],
    ['country:get:ic-no-alpha3', 'IC', 'en'],
    ['country:get:ea-no-alpha3', 'EA', 'en'],
    ['country:get:ac-no-numeric', 'AC', 'en'],
    ['country:get:de-timezones', 'DE', 'en'],
    ['country:get:unknown-xx', 'XX', 'en'],
] as [$id, $code, $locale]) {
    $countryCases[] = [
        'id' => $id,
        'op' => 'get',
        'country_code' => $code,
        'locale' => $locale,
        'expected' => outcome(static function () use ($countryRepo, $code, $locale) {
            $c = $countryRepo->get($code, $locale);
            return [
                'country_code' => $c->getCountryCode(),
                'name' => $c->getName(),
                'three_letter_code' => $c->getThreeLetterCode(),
                'numeric_code' => $c->getNumericCode(),
                'currency_code' => $c->getCurrencyCode(),
                'locale' => $c->getLocale(),
                'timezones' => $c->getTimezones(),
            ];
        }),
    ];
}

foreach ([
    ['country:list:en', 'en'],
    ['country:list:nl', 'nl'],
    ['country:list:fr-be', 'fr-BE'],
    ['country:list:de', 'de'],
    ['country:list:ja', 'ja'],
    ['country:list:zh-hans-alias', 'zh-CN'],
] as [$id, $locale]) {
    $list = $countryRepo->getList($locale);
    $countryCases[] = [
        'id' => $id,
        'op' => 'get_list',
        'locale' => $locale,
        'count' => count($list),
        'first_five' => array_slice(pairs($list), 0, 5),
        'last_five' => array_slice(pairs($list), -5),
        'sample' => [
            'BE' => $list['BE'] ?? null,
            'FR' => $list['FR'] ?? null,
            'NL' => $list['NL'] ?? null,
            'DE' => $list['DE'] ?? null,
            'US' => $list['US'] ?? null,
            'GB' => $list['GB'] ?? null,
            'JP' => $list['JP'] ?? null,
        ],
    ];
}

$allEn = $countryRepo->getAll('en');
$countryCases[] = [
    'id' => 'country:get-all:en-summary',
    'op' => 'get_all_summary',
    'locale' => 'en',
    'count' => count($allEn),
    'first_code' => array_key_first($allEn),
    'last_code' => array_key_last($allEn),
    'be' => [
        'country_code' => $allEn['BE']->getCountryCode(),
        'name' => $allEn['BE']->getName(),
        'three_letter_code' => $allEn['BE']->getThreeLetterCode(),
        'numeric_code' => $allEn['BE']->getNumericCode(),
        'currency_code' => $allEn['BE']->getCurrencyCode(),
    ],
];

writeJson('countries.json', ['cases' => $countryCases]);

// =========================================================================
// 3. Address formats & AddressFormatHelper
// =========================================================================
$formatRepo = new AddressFormatRepository();
$formatCases = [];

foreach ([
    'BE', 'US', 'GB', 'FR', 'NL', 'DE', 'LU', 'CH', 'JP', 'CN', 'KR', 'TW',
    'BR', 'CA', 'CO', 'IE', 'AU', 'IN', 'ES', 'IT', 'ZZ', 'XX',
] as $cc) {
    $f = $formatRepo->get($cc);
    $formatCases[] = [
        'id' => 'format:get:' . strtolower($cc),
        'op' => 'get',
        'country_code' => $cc,
        'expected' => [
            'country_code' => $f->getCountryCode(),
            'locale' => $f->getLocale(),
            'format' => $f->getFormat(),
            'local_format' => $f->getLocalFormat(),
            'used_fields' => array_values($f->getUsedFields()),
            'used_subdivision_fields' => array_values($f->getUsedSubdivisionFields()),
            'subdivision_data_fields' => array_values($f->getSubdivisionDataFields()),
            'subdivision_depth' => $f->getSubdivisionDepth(),
            'required_fields' => array_values($f->getRequiredFields()),
            'uppercase_fields' => array_values($f->getUppercaseFields()),
            'default_values' => $f->getDefaultValues(),
            'administrative_area_type' => $f->getAdministrativeAreaType(),
            'locality_type' => $f->getLocalityType(),
            'dependent_locality_type' => $f->getDependentLocalityType(),
            'postal_code_type' => $f->getPostalCodeType(),
            'postal_code_pattern' => $f->getPostalCodePattern(),
            'postal_code_prefix' => $f->getPostalCodePrefix(),
        ],
    ];
}

$allFormats = $formatRepo->getAll();
$allFormatKeys = array_keys($allFormats);
sort($allFormatKeys);
$formatCases[] = [
    'id' => 'format:get-all:summary',
    'op' => 'get_all_summary',
    'count' => count($allFormats),
    'codes' => $allFormatKeys,
];

$usFormat = $formatRepo->get('US');
$beFormat = $formatRepo->get('BE');
$overrides = new FieldOverrides([
    AddressField::ORGANIZATION => FieldOverride::REQUIRED,
    AddressField::ADDRESS_LINE2 => FieldOverride::HIDDEN,
    AddressField::ADDRESS_LINE3 => FieldOverride::HIDDEN,
    AddressField::POSTAL_CODE => FieldOverride::OPTIONAL,
]);

$formatCases[] = [
    'id' => 'format:helper:grouped-fields-us',
    'op' => 'grouped_fields',
    'country_code' => 'US',
    'overrides' => null,
    'expected' => AddressFormatHelper::getGroupedFields($usFormat->getFormat()),
];
$formatCases[] = [
    'id' => 'format:helper:grouped-fields-be-with-overrides',
    'op' => 'grouped_fields',
    'country_code' => 'BE',
    'overrides' => [
        'organization' => 'required',
        'addressLine2' => 'hidden',
        'addressLine3' => 'hidden',
        'postalCode' => 'optional',
    ],
    'expected' => AddressFormatHelper::getGroupedFields($beFormat->getFormat(), $overrides),
];
$formatCases[] = [
    'id' => 'format:helper:required-fields-be-with-overrides',
    'op' => 'required_fields',
    'country_code' => 'BE',
    'overrides' => [
        'organization' => 'required',
        'addressLine2' => 'hidden',
        'addressLine3' => 'hidden',
        'postalCode' => 'optional',
    ],
    'expected' => array_values(AddressFormatHelper::getRequiredFields($beFormat, $overrides)),
];

writeJson('address_formats.json', ['cases' => $formatCases]);

// =========================================================================
// 4. Subdivisions & SubdivisionUpdater
// =========================================================================
$subRepo = new SubdivisionRepository($formatRepo);
$subCases = [];

foreach ([
    ['subdivision:get:us-ca', 'CA', ['US']],
    ['subdivision:get:us-co', 'CO', ['US']],
    ['subdivision:get:br-ce', 'CE', ['BR']],
    ['subdivision:get:br-ce-fortaleza', 'Fortaleza', ['BR', 'CE']],
    ['subdivision:get:cn-bj', 'BJ', ['CN']],
    ['subdivision:get:cn-bj-dongcheng', 'Dongcheng Qu', ['CN', 'BJ']],
    ['subdivision:get:cn-hk-pattern', 'HK', ['CN']],
    ['subdivision:get:jp-13', '13', ['JP']],
    ['subdivision:get:co-dc-pattern', 'DC', ['CO']],
    ['subdivision:get:co-ant-pattern', 'ANT', ['CO']],
    ['subdivision:get:es-m', 'M', ['ES']],
    ['subdivision:get:ca-qc', 'QC', ['CA']],
    ['subdivision:get:us-missing', 'XX', ['US']],
    ['subdivision:get:be-none', 'BRU', ['BE']],
] as [$id, $subId, $parents]) {
    $sub = $subRepo->get($subId, $parents);
    $subCases[] = [
        'id' => $id,
        'op' => 'get',
        'subdivision_id' => $subId,
        'parents' => $parents,
        'expected' => $sub ? [
            'country_code' => $sub->getCountryCode(),
            'parent_id' => $sub->getParent()?->getId(),
            'id' => $sub->getId(),
            'code' => $sub->getCode(),
            'local_code' => $sub->getLocalCode(),
            'name' => $sub->getName(),
            'local_name' => $sub->getLocalName(),
            'locale' => $sub->getLocale(),
            'postal_code_pattern' => $sub->getPostalCodePattern(),
            'has_children' => $sub->hasChildren(),
            'children_count' => $sub->getChildren()->count(),
        ] : null,
    ];
}

foreach ([
    ['subdivision:list:us-en', ['US'], 'en'],
    ['subdivision:list:jp-en', ['JP'], 'en'],
    ['subdivision:list:jp-ja', ['JP'], 'ja'],
    ['subdivision:list:cn-en', ['CN'], 'en'],
    ['subdivision:list:cn-zh-hans', ['CN'], 'zh-Hans'],
    ['subdivision:list:cn-bj-zh-hans', ['CN', 'BJ'], 'zh-Hans'],
    ['subdivision:list:br-ce-en', ['BR', 'CE'], 'en'],
    ['subdivision:list:be-empty', ['BE'], 'en'],
] as [$id, $parents, $locale]) {
    $list = $subRepo->getList($parents, $locale);
    $subCases[] = [
        'id' => $id,
        'op' => 'get_list',
        'parents' => $parents,
        'locale' => $locale,
        'count' => count($list),
        'first_five' => array_slice(pairs($list), 0, 5),
        'last_three' => array_slice(pairs($list), -3),
    ];
}

foreach ([
    ['subdivision:updater:jp-tokyo', 'JP', 'Tokyo'],
    ['subdivision:updater:es-madrid', 'ES', 'Madrid'],
    ['subdivision:updater:in-or', 'IN', 'OR'],
    ['subdivision:updater:br-acu', 'BR', 'Açu'],
    ['subdivision:updater:kr-seoul', 'KR', 'Seoul'],
    ['subdivision:updater:us-unchanged', 'US', 'CA'],
    ['subdivision:updater:single-char', 'ES', 'M'],
    ['subdivision:updater:unknown-country', 'BE', 'Antwerpen'],
] as [$id, $cc, $val]) {
    $subCases[] = [
        'id' => $id,
        'op' => 'update_value',
        'country_code' => $cc,
        'value' => $val,
        'expected' => SubdivisionUpdater::updateValue($cc, $val),
    ];
}

writeJson('subdivisions.json', ['cases' => $subCases]);

// =========================================================================
// 5. Formatters (DefaultFormatter & PostalLabelFormatter)
// All addresses below are 100% synthetic.
// =========================================================================
$defaultFormatter = new DefaultFormatter($formatRepo, $countryRepo, $subRepo);
$postalFormatter = new PostalLabelFormatter($formatRepo, $countryRepo, $subRepo);
$formatterCases = [];

$syntheticAddresses = [
    'be_full' => [
        'country_code' => 'BE',
        'organization' => 'Example Logistics NV',
        'given_name' => 'Jane',
        'family_name' => 'Van Placeholder',
        'address_line1' => 'Voorbeeldstraat 42',
        'address_line2' => 'Bus 3',
        'postal_code' => '1000',
        'locality' => 'Brussel',
    ],
    'be_minimal' => [
        'country_code' => 'BE',
        'address_line1' => 'Rue de l\'Exemple 17',
        'postal_code' => '4000',
        'locality' => 'Liège',
    ],
    'us_full' => [
        'country_code' => 'US',
        'given_name' => 'Alex',
        'family_name' => 'Placeholder',
        'organization' => 'Example Corp',
        'address_line1' => '123 Example Lane',
        'locality' => 'Sampletown',
        'administrative_area' => 'CA',
        'postal_code' => '94043',
    ],
    'us_partial_separators' => [
        'country_code' => 'US',
        'address_line1' => '123 Example Lane',
        'administrative_area' => 'CO',
    ],
    'us_xss' => [
        'country_code' => 'US',
        'given_name' => '<script>alert("x")</script>',
        'family_name' => 'O\'Placeholder & Co',
        'address_line1' => '100 <b>Example</b> Blvd',
        'locality' => 'Testville',
        'administrative_area' => 'NY',
        'postal_code' => '10001',
    ],
    'us_strip_tags_edge' => [
        'country_code' => 'US',
        'given_name' => 'left<!-->right',
        'family_name' => 'head<!--->tail',
        'address_line1' => '10 <?php > ?>Example<?xml> Lane',
        'locality' => 'Testville',
        'administrative_area' => 'NY',
        'postal_code' => '10001',
    ],
    'fr_full' => [
        'country_code' => 'FR',
        'given_name' => 'Camille',
        'family_name' => 'Exemple',
        'address_line1' => '12 Avenue de l\'Exemple',
        'postal_code' => '75001',
        'locality' => 'Paris',
    ],
    'ch_full' => [
        'country_code' => 'CH',
        'given_name' => 'Robin',
        'family_name' => 'Beispiel',
        'address_line1' => 'Beispielweg 8',
        'postal_code' => '8001',
        'locality' => 'Zürich',
    ],
    'fi_prefix' => [
        'country_code' => 'FI',
        'given_name' => 'Aino',
        'family_name' => 'Esimerkki',
        'address_line1' => 'Esimerkkikatu 5',
        'postal_code' => '00100',
        'locality' => 'Helsinki',
    ],
    'jp_latin' => [
        'country_code' => 'JP',
        'given_name' => 'Hana',
        'family_name' => 'Example',
        'address_line1' => '1-2-3 Sample-cho',
        'locality' => 'Chiyoda-ku',
        'administrative_area' => '13',
        'postal_code' => '100-0001',
        'locale' => 'en',
    ],
    'jp_local' => [
        'country_code' => 'JP',
        'given_name' => '花子',
        'family_name' => '見本',
        'address_line1' => '見本町1-2-3',
        'locality' => '千代田区',
        'administrative_area' => '13',
        'postal_code' => '100-0001',
        'locale' => 'ja',
    ],
    'cn_local' => [
        'country_code' => 'CN',
        'given_name' => '明',
        'family_name' => '示例',
        'address_line1' => '示例路88号',
        'dependent_locality' => 'Dongcheng Qu',
        'locality' => 'Beijing Shi',
        'administrative_area' => 'BJ',
        'postal_code' => '100010',
        'locale' => 'zh-Hans',
    ],
    'gb_full' => [
        'country_code' => 'GB',
        'given_name' => 'Sam',
        'family_name' => 'Placeholder',
        'address_line1' => '10 Example Crescent',
        'locality' => 'Sampleford',
        'postal_code' => 'SW1A 1AA',
    ],
];

foreach ([
    ['formatter:default:be-html-en', 'be_full', []],
    ['formatter:default:be-text-nl', 'be_full', ['html' => false, 'locale' => 'nl']],
    ['formatter:default:be-html-fr-be', 'be_minimal', ['locale' => 'fr-BE']],
    ['formatter:default:us-html-en', 'us_full', []],
    ['formatter:default:us-text-fr', 'us_full', ['html' => false, 'locale' => 'fr']],
    ['formatter:default:us-custom-tag', 'us_full', ['html_tag' => 'div', 'html_attributes' => ['class' => ['address', 'postal'], 'translate' => 'no']]],
    ['formatter:default:us-partial-separators', 'us_partial_separators', ['html' => false]],
    ['formatter:default:us-xss-html', 'us_xss', ['html' => true]],
    ['formatter:default:us-xss-text', 'us_xss', ['html' => false]],
    ['formatter:default:us-strip-tags-edge', 'us_strip_tags_edge', ['html' => false]],
    ['formatter:default:jp-latin-text', 'jp_latin', ['html' => false, 'locale' => 'en']],
    ['formatter:default:jp-local-html', 'jp_local', ['html' => true, 'locale' => 'ja']],
    ['formatter:default:jp-local-text', 'jp_local', ['html' => false, 'locale' => 'ja']],
    ['formatter:default:cn-local-text', 'cn_local', ['html' => false, 'locale' => 'zh-Hans']],
    ['formatter:default:gb-text', 'gb_full', ['html' => false, 'locale' => 'en']],
] as [$id, $addrKey, $opts]) {
    $addr = makeAddress($syntheticAddresses[$addrKey]);
    $formatterCases[] = [
        'id' => $id,
        'formatter' => 'default',
        'address' => $syntheticAddresses[$addrKey],
        'options' => $opts,
        'expected' => outcome(static fn () => $defaultFormatter->format($addr, $opts)),
    ];
}

foreach ([
    ['formatter:postal:be-domestic', 'be_full', ['origin_country' => 'BE', 'locale' => 'nl']],
    ['formatter:postal:be-from-us', 'be_full', ['origin_country' => 'US', 'locale' => 'en']],
    ['formatter:postal:be-from-fr', 'be_minimal', ['origin_country' => 'FR', 'locale' => 'fr']],
    ['formatter:postal:us-domestic', 'us_full', ['origin_country' => 'US', 'locale' => 'en']],
    ['formatter:postal:us-from-fr', 'us_full', ['origin_country' => 'FR', 'locale' => 'fr']],
    ['formatter:postal:us-from-be-nl', 'us_full', ['origin_country' => 'BE', 'locale' => 'nl']],
    ['formatter:postal:fr-from-be', 'fr_full', ['origin_country' => 'BE', 'locale' => 'fr']],
    ['formatter:postal:ch-from-be-prefix', 'ch_full', ['origin_country' => 'BE', 'locale' => 'nl']],
    ['formatter:postal:fi-from-be-prefix', 'fi_prefix', ['origin_country' => 'BE', 'locale' => 'en']],
    ['formatter:postal:fi-domestic-no-prefix', 'fi_prefix', ['origin_country' => 'FI', 'locale' => 'en']],
    ['formatter:postal:gb-domestic-uppercase', 'gb_full', ['origin_country' => 'GB', 'locale' => 'en']],
    ['formatter:postal:jp-domestic-local', 'jp_local', ['origin_country' => 'JP', 'locale' => 'ja']],
    ['formatter:postal:jp-international-en', 'jp_latin', ['origin_country' => 'BE', 'locale' => 'en']],
    ['formatter:postal:missing-origin-error', 'be_full', ['locale' => 'en']],
] as [$id, $addrKey, $opts]) {
    $addr = makeAddress($syntheticAddresses[$addrKey]);
    $formatterCases[] = [
        'id' => $id,
        'formatter' => 'postal_label',
        'address' => $syntheticAddresses[$addrKey],
        'options' => $opts,
        'expected' => outcome(static fn () => $postalFormatter->format($addr, $opts)),
    ];
}

writeJson('formatters.json', ['cases' => $formatterCases]);

// =========================================================================
// 6. PostalCodeHelper & Zones
// =========================================================================
$zoneCases = [];

foreach ([
    ['postal-helper:exact-match', '1000', '1000, 2000, 8000', ''],
    ['postal-helper:range-match', '6992', '6691, 6991:6993', ''],
    ['postal-helper:range-miss', '6994', '6691, 6991:6993', ''],
    ['postal-helper:exclude-hit', '6992', null, '6691, 6991:6993'],
    ['postal-helper:exclude-miss', '1010', null, '6691, 6991:6993'],
    ['postal-helper:regex-match', '35123', '/(35|38)[0-9]{3}/', ''],
    ['postal-helper:regex-miss', '28001', '/(35|38)[0-9]{3}/', ''],
    ['postal-helper:regex-ci-match', 'ze1 0aa', '/ZE[0-9]/i', ''],
    ['postal-helper:include-and-exclude', '1000', '1000:1999', '1000'],
    ['postal-helper:empty-rules', '8000', '', ''],
] as [$id, $postal, $inc, $exc]) {
    $zoneCases[] = [
        'id' => $id,
        'op' => 'postal_code_match',
        'postal_code' => $postal,
        'include_rule' => $inc,
        'exclude_rule' => $exc,
        'expected' => PostalCodeHelper::match($postal, $inc, $exc),
    ];
}

$beneluxDef = [
    'id' => 'benelux',
    'label' => 'Benelux',
    'territories' => [
        ['country_code' => 'BE'],
        ['country_code' => 'NL'],
        ['country_code' => 'LU'],
    ],
];
$germanVatDef = [
    'id' => 'german_vat',
    'label' => 'German VAT',
    'territories' => [
        ['country_code' => 'DE'],
        ['country_code' => 'AT', 'included_postal_codes' => '6691, 6991:6993'],
    ],
];
$austriaMinusDef = [
    'id' => 'austria_excl',
    'label' => 'Austria (excluding Kleinwalsertal/Jungholz)',
    'territories' => [
        ['country_code' => 'AT', 'excluded_postal_codes' => '6691, 6991:6993'],
    ],
];
$usWestDef = [
    'id' => 'us_west',
    'label' => 'US West',
    'territories' => [
        ['country_code' => 'US', 'administrative_area' => 'CA'],
        ['country_code' => 'US', 'administrative_area' => 'NV'],
    ],
];
$beBrusselsDef = [
    'id' => 'be_brussels',
    'label' => 'Brussels Capital',
    'territories' => [
        ['country_code' => 'BE', 'included_postal_codes' => '1000:1299'],
    ],
];

foreach ([
    ['zone:benelux:be-match', $beneluxDef, ['country_code' => 'BE', 'postal_code' => '1000']],
    ['zone:benelux:fr-miss', $beneluxDef, ['country_code' => 'FR', 'postal_code' => '75001']],
    ['zone:german-vat:de-match', $germanVatDef, ['country_code' => 'DE', 'postal_code' => '10115']],
    ['zone:german-vat:at-6992-match', $germanVatDef, ['country_code' => 'AT', 'postal_code' => '6992']],
    ['zone:german-vat:at-1010-miss', $germanVatDef, ['country_code' => 'AT', 'postal_code' => '1010']],
    ['zone:austria-excl:at-6992-excluded', $austriaMinusDef, ['country_code' => 'AT', 'postal_code' => '6992']],
    ['zone:austria-excl:at-1010-match', $austriaMinusDef, ['country_code' => 'AT', 'postal_code' => '1010']],
    ['zone:us-west:ca-match', $usWestDef, ['country_code' => 'US', 'administrative_area' => 'CA']],
    ['zone:us-west:ny-miss', $usWestDef, ['country_code' => 'US', 'administrative_area' => 'NY']],
    ['zone:be-brussels:1000-match', $beBrusselsDef, ['country_code' => 'BE', 'postal_code' => '1000']],
    ['zone:be-brussels:8000-miss', $beBrusselsDef, ['country_code' => 'BE', 'postal_code' => '8000']],
] as [$id, $zoneDef, $addrFields]) {
    $zone = new Zone($zoneDef);
    $zoneCases[] = [
        'id' => $id,
        'op' => 'zone_match',
        'zone' => $zoneDef,
        'address' => $addrFields,
        'expected' => $zone->match(makeAddress($addrFields)),
    ];
}

writeJson('zones.json', ['cases' => $zoneCases]);

// =========================================================================
// 7. Validation (CountryConstraint & AddressFormatConstraint)
// =========================================================================
$validator = Validation::createValidator();
$validationCases = [];

foreach ([
    ['validation:country:be-valid', 'BE'],
    ['validation:country:us-valid', 'US'],
    ['validation:country:empty-passes', ''],
    ['validation:country:xx-invalid', 'XX'],
    ['validation:country:lowercase-be-invalid', 'be'],
] as [$id, $code]) {
    $violations = $validator->validate($code, new CountryConstraint());
    $validationCases[] = [
        'id' => $id,
        'op' => 'country_constraint',
        'country_code' => $code,
        'valid' => count($violations) === 0,
        'violation_count' => count($violations),
    ];
}

foreach ([
    ['validation:address:be-valid', $syntheticAddresses['be_full'], [], true],
    ['validation:address:be-missing-required', ['country_code' => 'BE'], [], true],
    ['validation:address:be-unused-admin-area', [
        'country_code' => 'BE',
        'administrative_area' => 'VLG',
        'address_line1' => 'Voorbeeldstraat 1',
        'postal_code' => '8000',
        'locality' => 'Brugge',
    ], [], true],
    ['validation:address:be-invalid-postal-3-digits', [
        'country_code' => 'BE',
        'address_line1' => 'Voorbeeldstraat 1',
        'postal_code' => '999',
        'locality' => 'Brussel',
    ], [], true],
    ['validation:address:be-invalid-postal-5-digits', [
        'country_code' => 'BE',
        'address_line1' => 'Voorbeeldstraat 1',
        'postal_code' => '10000',
        'locality' => 'Brussel',
    ], [], true],
    ['validation:address:be-invalid-postal-alpha', [
        'country_code' => 'BE',
        'address_line1' => 'Voorbeeldstraat 1',
        'postal_code' => 'ABCD',
        'locality' => 'Brussel',
    ], [], true],
    ['validation:address:be-skip-postal-validation', [
        'country_code' => 'BE',
        'address_line1' => 'Voorbeeldstraat 1',
        'postal_code' => 'INVALID',
        'locality' => 'Brussel',
    ], [], false],
    ['validation:address:be-overrides-optional-postal', [
        'country_code' => 'BE',
        'address_line1' => 'Voorbeeldstraat 1',
        'locality' => 'Brussel',
    ], ['postalCode' => 'optional'], true],
    ['validation:address:us-valid', $syntheticAddresses['us_full'], [], true],
    ['validation:address:us-invalid-state', [
        'country_code' => 'US',
        'address_line1' => '123 Example Lane',
        'locality' => 'Sampletown',
        'administrative_area' => 'ZZ',
        'postal_code' => '94043',
    ], [], true],
    ['validation:address:co-subdivision-postal-valid', [
        'country_code' => 'CO',
        'address_line1' => 'Calle Ejemplo 10',
        'locality' => 'Bogotá',
        'administrative_area' => 'DC',
        'postal_code' => '110111',
    ], [], true],
    ['validation:address:co-subdivision-postal-mismatch', [
        'country_code' => 'CO',
        'address_line1' => 'Calle Ejemplo 10',
        'locality' => 'Bogotá',
        'administrative_area' => 'DC',
        'postal_code' => '050001',
    ], [], true],
    ['validation:address:cn-hk-subdivision-postal-valid', [
        'country_code' => 'CN',
        'address_line1' => '88 Sample Road',
        'locality' => 'Hong Kong',
        'administrative_area' => 'HK',
        'postal_code' => '999077',
    ], [], true],
    ['validation:address:empty-country-noop', ['address_line1' => 'No country'], [], true],
] as [$id, $addrFields, $overrideMap, $validatePostal]) {
    $constraintOpts = ['validatePostalCode' => $validatePostal];
    if (! empty($overrideMap)) {
        $constraintOpts['fieldOverrides'] = new FieldOverrides($overrideMap);
    }
    $violations = $validator->validate(makeAddress($addrFields), new AddressFormatConstraint($constraintOpts));
    $vList = [];
    foreach ($violations as $v) {
        $vList[] = [
            'field' => trim($v->getPropertyPath(), '[]'),
            'message' => $v->getMessage(),
        ];
    }
    $validationCases[] = [
        'id' => $id,
        'op' => 'address_format_constraint',
        'address' => $addrFields,
        'overrides' => $overrideMap,
        'validate_postal_code' => $validatePostal,
        'valid' => count($vList) === 0,
        'violations' => $vList,
    ];
}

writeJson('validation.json', ['cases' => $validationCases]);

echo sprintf(
    "core fixtures generated: locales=%d countries=%d formats=%d subdivisions=%d formatters=%d zones=%d validation=%d\n",
    count($localeCases),
    count($countryCases),
    count($formatCases),
    count($subCases),
    count($formatterCases),
    count($zoneCases),
    count($validationCases)
);
