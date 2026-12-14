package main;
use strict;
use warnings;
use Test2::V0;
use File::Spec;
use FindBin;
use version ();
use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
use Math::RiceMath::MaterialsOptical;

# Given the release, when parsed, then each module has the strict CPAN version.
for my $value ( $Math::RiceMath::MaterialsOptical::VERSION,
    $Math::RiceMath::MaterialsOptical::FFI::VERSION,
    $Math::RiceMath::MaterialsOptical::Error::VERSION )
{
    ok( version::is_strict($value), 'strict version' );
    is( $value, 'v0.1.1', 'release version' );
}

# Given an operating system, when names are selected, then native suffixes agree.
is( [ Math::RiceMath::MaterialsOptical::_library_names('MSWin32') ],
    [qw(ricemath_materials_optical_capi.dll libricemath_materials_optical_capi.dll)],
    'Windows DLL names' );
is( [ Math::RiceMath::MaterialsOptical::_library_names('darwin') ],
    ['libricemath_materials_optical_capi.dylib'], 'macOS name' );
is( [ Math::RiceMath::MaterialsOptical::_library_names('linux') ],
    ['libricemath_materials_optical_capi.so'], 'Linux name' );
done_testing;
1;
