<?php

/**
 * The PHP oracle for galahad/laravel-addressing 4.0.0 conformance fixtures.
 *
 * Boots galahad/laravel-addressing 4.0.0 with real Illuminate validation, translation,
 * config, and routing components, and writes deterministic JSON fixtures to
 * conformance/fixtures/laravel.json. Never edit generated fixtures by hand.
 */

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use CommerceGuys\Addressing\AddressFormat\AddressFormatRepository;
use CommerceGuys\Addressing\Country\CountryRepository;
use CommerceGuys\Addressing\Subdivision\SubdivisionRepository;
use Galahad\LaravelAddressing\LaravelAddressing;
use Galahad\LaravelAddressing\Support\Http\AdministrativeAreasController;
use Galahad\LaravelAddressing\Support\Http\CountriesController;
use Galahad\LaravelAddressing\Support\Validation\Validator as AddressingValidator;
use Illuminate\Config\Repository as ConfigRepository;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Http\Request;
use Illuminate\Translation\FileLoader;
use Illuminate\Translation\Translator;
use Illuminate\Validation\Factory as ValidationFactory;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

$outDir = dirname(__DIR__) . '/fixtures';
if (! is_dir($outDir)) {
    mkdir($outDir, 0775, true);
}

function encodeJson(mixed $value): string
{
    return json_encode($value, JSON_PRETTY_PRINT | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR) . "\n";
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

$addressFormatRepo = new AddressFormatRepository();
$countryRepo = new CountryRepository('en', 'en');
$subdivisionRepo = new SubdivisionRepository($addressFormatRepo);
$addressing = new LaravelAddressing($countryRepo, $subdivisionRepo, $addressFormatRepo, 'en', 'en');

// Translation setup using galahad/laravel-addressing's real lang files.
$langPath = __DIR__ . '/vendor/galahad/laravel-addressing/lang';
$loader = new FileLoader(new Filesystem(), $langPath);
$loader->addNamespace('laravel-addressing', $langPath);
$translatorEn = new Translator($loader, 'en');
$translatorPtBr = new Translator($loader, 'pt-br');

// Illuminate Validation factory with all 7 galahad/laravel-addressing extensions registered.
$validationFactory = new ValidationFactory($translatorEn);
$addrValidator = new AddressingValidator($addressing);
$validationFactory->extend('country', Closure::fromCallable([$addrValidator, 'looseCountry']));
$validationFactory->extend('country_code', Closure::fromCallable([$addrValidator, 'countryCode']));
$validationFactory->extend('country_name', Closure::fromCallable([$addrValidator, 'countryName']));
$validationFactory->extend('administrative_area', Closure::fromCallable([$addrValidator, 'looseAdministrativeArea']));
$validationFactory->extend('administrative_area_code', Closure::fromCallable([$addrValidator, 'administrativeArea']));
$validationFactory->extend('administrative_area_name', Closure::fromCallable([$addrValidator, 'administrativeAreaName']));
$validationFactory->extend('postal_code', Closure::fromCallable([$addrValidator, 'postalCode']));

$cases = [];

// 1. Config defaults
$defaultConfig = require __DIR__ . '/vendor/galahad/laravel-addressing/config/addressing.php';
$cases[] = [
    'id' => 'laravel:config:defaults',
    'op' => 'config_defaults',
    'expected' => $defaultConfig,
];

// 2. Translations (en and pt-br)
$cases[] = [
    'id' => 'laravel:translations:en',
    'op' => 'translations',
    'locale' => 'en',
    'expected' => require $langPath . '/en/validation.php',
];
$cases[] = [
    'id' => 'laravel:translations:pt-br',
    'op' => 'translations',
    'locale' => 'pt-br',
    'expected' => require $langPath . '/pt-br/validation.php',
];

// 3. Addressing facade / service lookups
foreach ([
    ['laravel:country:be-upper', 'BE'],
    ['laravel:country:be-lower', 'be'],
    ['laravel:country:us', 'US'],
    ['laravel:country:unknown-xx', 'XX'],
] as [$id, $code]) {
    $c = $addressing->country($code);
    $cases[] = [
        'id' => $id,
        'op' => 'country',
        'code' => $code,
        'expected' => $c ? [
            'country_code' => $c->getCountryCode(),
            'name' => $c->getName(),
            'administrative_area_label' => $c->getAdministrativeAreaLabel(),
            'locality_label' => $c->getLocalityLabel(),
            'administrative_area_count' => $c->administrativeAreas()->count(),
        ] : null,
    ];
}

$cases[] = [
    'id' => 'laravel:country-or-fail:unknown-xx',
    'op' => 'country_or_fail',
    'code' => 'XX',
    'expected' => outcome(static fn () => $addressing->countryOrFail('XX')->getCountryCode()),
];

foreach ([
    ['laravel:country-by-name:belgium', 'Belgium'],
    ['laravel:country-by-name:belgium-ci', 'bElGiUm'],
    ['laravel:country-by-name:united-states', 'United States'],
    ['laravel:country-by-name:invalid', 'Nowhereland'],
] as [$id, $name]) {
    $c = $addressing->countryByName($name);
    $cases[] = [
        'id' => $id,
        'op' => 'country_by_name',
        'name' => $name,
        'expected' => $c?->getCountryCode(),
    ];
}

foreach ([
    ['laravel:find-country:by-code', 'BE'],
    ['laravel:find-country:by-name', 'Belgium'],
    ['laravel:find-country:missing', 'ZZ'],
] as [$id, $input]) {
    $c = $addressing->findCountry($input);
    $cases[] = [
        'id' => $id,
        'op' => 'find_country',
        'input' => $input,
        'expected' => $c?->getCountryCode(),
    ];
}

$us = $addressing->country('US');
$be = $addressing->country('BE');
$cases[] = [
    'id' => 'laravel:country-entity:is',
    'op' => 'country_is',
    'expected' => [
        'us_is_us' => $us->is($addressing->country('us')),
        'us_is_be' => $us->is($be),
        'us_is_null' => $us->is(null),
    ],
];

foreach ([
    ['laravel:admin-area:us-pa', 'US', 'PA'],
    ['laravel:admin-area:us-pa-lower', 'US', 'pa'],
    ['laravel:admin-area:us-missing', 'US', 'XX'],
    ['laravel:admin-area:be-empty', 'BE', 'BRU'],
] as [$id, $cc, $areaCode]) {
    $area = $addressing->country($cc)->administrativeArea($areaCode);
    $cases[] = [
        'id' => $id,
        'op' => 'administrative_area',
        'country_code' => $cc,
        'code' => $areaCode,
        'expected' => $area ? [
            'code' => $area->getCode(),
            'name' => $area->getName(),
            'locale' => $area->getLocale(),
        ] : null,
    ];
}

$cases[] = [
    'id' => 'laravel:admin-area-or-fail:us-xx',
    'op' => 'administrative_area_or_fail',
    'country_code' => 'US',
    'code' => 'XX',
    'expected' => outcome(static fn () => $us->administrativeAreaOrFail('XX')->getCode()),
];

foreach ([
    ['laravel:admin-area-by-name:pennsylvania', 'US', 'Pennsylvania'],
    ['laravel:admin-area-by-name:pennsylvania-ci', 'US', 'pennsylvania'],
    ['laravel:admin-area-by-name:missing', 'US', 'Atlantis'],
] as [$id, $cc, $name]) {
    $area = $addressing->country($cc)->administrativeAreaByName($name);
    $cases[] = [
        'id' => $id,
        'op' => 'administrative_area_by_name',
        'country_code' => $cc,
        'name' => $name,
        'expected' => $area?->getCode(),
    ];
}

foreach ([
    ['laravel:find-admin-area:by-code', 'US', 'CA'],
    ['laravel:find-admin-area:by-name', 'US', 'California'],
    ['laravel:find-admin-area:missing', 'US', 'Nope'],
] as [$id, $cc, $input]) {
    $area = $addressing->country($cc)->findAdministrativeArea($input);
    $cases[] = [
        'id' => $id,
        'op' => 'find_administrative_area',
        'country_code' => $cc,
        'input' => $input,
        'expected' => $area?->getCode(),
    ];
}

$selectUs = $us->administrativeAreas()->toSelectArray();
$cases[] = [
    'id' => 'laravel:select-array:us-states',
    'op' => 'to_select_array',
    'country_code' => 'US',
    'sample' => [
        'AL' => $selectUs['AL'] ?? null,
        'CA' => $selectUs['CA'] ?? null,
        'PA' => $selectUs['PA'] ?? null,
        'WY' => $selectUs['WY'] ?? null,
    ],
];

// 4. All 7 Validation rules
foreach ([
    ['laravel:rule:country-code-valid-be', ['country' => 'BE'], ['country' => 'country_code']],
    ['laravel:rule:country-code-valid-lower', ['country' => 'be'], ['country' => 'country_code']],
    ['laravel:rule:country-code-invalid', ['country' => 'ZZ'], ['country' => 'country_code']],
    ['laravel:rule:country-code-name-rejected', ['country' => 'Belgium'], ['country' => 'country_code']],
    ['laravel:rule:country-name-valid-be', ['country' => 'Belgium'], ['country' => 'country_name']],
    ['laravel:rule:country-name-invalid', ['country' => 'Belguim'], ['country' => 'country_name']],
    ['laravel:rule:country-loose-code', ['country' => 'BE'], ['country' => 'country']],
    ['laravel:rule:country-loose-name', ['country' => 'Belgium'], ['country' => 'country']],
    ['laravel:rule:country-loose-invalid', ['country' => 'Nowhere'], ['country' => 'country']],
    ['laravel:rule:admin-area-code-valid', ['country' => 'US', 'state' => 'PA'], ['state' => 'administrative_area_code:country']],
    ['laravel:rule:admin-area-code-default-field', ['country' => 'US', 'state' => 'CA'], ['state' => 'administrative_area_code']],
    ['laravel:rule:admin-area-code-invalid', ['country' => 'US', 'state' => 'XX'], ['state' => 'administrative_area_code:country']],
    ['laravel:rule:admin-area-code-country-without-areas', ['country' => 'BE', 'state' => 'anything'], ['state' => 'administrative_area_code:country']],
    ['laravel:rule:admin-area-name-valid', ['country' => 'US', 'state' => 'Pennsylvania'], ['state' => 'administrative_area_name:country']],
    ['laravel:rule:admin-area-name-invalid', ['country' => 'US', 'state' => 'PA'], ['state' => 'administrative_area_name:country']],
    ['laravel:rule:admin-area-loose-code', ['country' => 'US', 'state' => 'PA'], ['state' => 'administrative_area:country']],
    ['laravel:rule:admin-area-loose-name', ['country' => 'US', 'state' => 'Pennsylvania'], ['state' => 'administrative_area:country']],
    ['laravel:rule:admin-area-loose-invalid', ['country' => 'US', 'state' => 'Invalid'], ['state' => 'administrative_area:country']],
    ['laravel:rule:admin-area-missing-country', ['state' => 'PA'], ['state' => 'administrative_area:country']],
    ['laravel:rule:postal-be-valid-1000', ['country' => 'BE', 'postal_code' => '1000'], ['postal_code' => 'postal_code:country']],
    ['laravel:rule:postal-be-valid-8000', ['country' => 'BE', 'postal_code' => '8000'], ['postal_code' => 'postal_code:country']],
    ['laravel:rule:postal-be-invalid-3-digits', ['country' => 'BE', 'postal_code' => '999'], ['postal_code' => 'postal_code:country']],
    ['laravel:rule:postal-be-invalid-alpha', ['country' => 'BE', 'postal_code' => 'ABCD'], ['postal_code' => 'postal_code:country']],
    ['laravel:rule:postal-gb-valid', ['country' => 'GB', 'postal_code' => 'SW1A 1AA'], ['postal_code' => 'postal_code']],
    ['laravel:rule:postal-ie-empty-optional', ['country' => 'IE', 'postal_code' => ''], ['postal_code' => 'postal_code']],
    ['laravel:rule:postal-us-valid', ['country' => 'US', 'state' => 'CO', 'code' => '80301'], ['code' => 'postal_code:country,state']],
    ['laravel:rule:postal-missing-country', ['postal_code' => '1000'], ['postal_code' => 'postal_code']],
] as [$id, $data, $rules]) {
    $v = $validationFactory->make($data, $rules);
    $cases[] = [
        'id' => $id,
        'op' => 'validate',
        'data' => $data,
        'rules' => $rules,
        'expected' => ! $v->fails(),
    ];
}

// 5. HTTP JSON controllers
$configRepo = new ConfigRepository(['addressing' => $defaultConfig]);

$countriesController = new CountriesController();
$countriesResp = $countriesController($addressing, $configRepo, Request::create('/galahad/addressing/countries', 'GET'));
$countriesPayload = json_decode((string) $countriesResp->getContent(), true, 512, JSON_THROW_ON_ERROR);
$cases[] = [
    'id' => 'laravel:route:countries',
    'op' => 'route_countries',
    'status' => $countriesResp->getStatusCode(),
    'label' => $countriesPayload['label'],
    'options_sample' => [
        'BE' => $countriesPayload['options']['BE'] ?? null,
        'FR' => $countriesPayload['options']['FR'] ?? null,
        'US' => $countriesPayload['options']['US'] ?? null,
    ],
];

$areasController = new AdministrativeAreasController();
$usAreasResp = $areasController($addressing, $configRepo, Request::create('/galahad/addressing/countries/us/administrative-areas', 'GET'), 'us');
$usAreasPayload = json_decode((string) $usAreasResp->getContent(), true, 512, JSON_THROW_ON_ERROR);
$cases[] = [
    'id' => 'laravel:route:admin-areas-us',
    'op' => 'route_admin_areas',
    'country_code' => 'us',
    'status' => $usAreasResp->getStatusCode(),
    'label' => $usAreasPayload['label'],
    'response_country_code' => $usAreasPayload['country_code'],
    'options_sample' => [
        'AL' => $usAreasPayload['options']['AL'] ?? null,
        'CA' => $usAreasPayload['options']['CA'] ?? null,
        'WY' => $usAreasPayload['options']['WY'] ?? null,
    ],
];

$caAreasResp = $areasController($addressing, $configRepo, Request::create('/galahad/addressing/countries/ca/administrative-areas', 'GET'), 'ca');
$caAreasPayload = json_decode((string) $caAreasResp->getContent(), true, 512, JSON_THROW_ON_ERROR);
$cases[] = [
    'id' => 'laravel:route:admin-areas-ca',
    'op' => 'route_admin_areas',
    'country_code' => 'ca',
    'status' => $caAreasResp->getStatusCode(),
    'label' => $caAreasPayload['label'],
    'response_country_code' => $caAreasPayload['country_code'],
    'options_sample' => [
        'ON' => $caAreasPayload['options']['ON'] ?? null,
        'QC' => $caAreasPayload['options']['QC'] ?? null,
    ],
];

$beAreasResp = $areasController($addressing, $configRepo, Request::create('/galahad/addressing/countries/be/administrative-areas', 'GET'), 'be');
$beAreasRaw = (string) $beAreasResp->getContent();
$beAreasPayload = json_decode($beAreasRaw, true, 512, JSON_THROW_ON_ERROR);
$beAreasObj = json_decode($beAreasRaw, false, 512, JSON_THROW_ON_ERROR);
$cases[] = [
    'id' => 'laravel:route:admin-areas-be-empty',
    'op' => 'route_admin_areas',
    'country_code' => 'be',
    'status' => $beAreasResp->getStatusCode(),
    'label' => $beAreasPayload['label'],
    'response_country_code' => $beAreasPayload['country_code'],
    'options_count' => count($beAreasPayload['options']),
    'options_json' => json_encode($beAreasObj->options, JSON_THROW_ON_ERROR),
];

$cases[] = [
    'id' => 'laravel:route:admin-areas-unknown-404',
    'op' => 'route_admin_areas_not_found',
    'country_code' => 'xx',
    'expected' => outcome(static fn () => $areasController(
        $addressing,
        $configRepo,
        Request::create('/galahad/addressing/countries/xx/administrative-areas', 'GET'),
        'xx'
    )),
];

file_put_contents("{$outDir}/laravel.json", encodeJson(['cases' => $cases]));

echo sprintf("laravel fixtures generated: %d\n", count($cases));
