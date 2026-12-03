package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Find;
use File::Spec;
use FindBin;

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my @listed;
open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or croak "MANIFEST: $!";
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line eq q{};
    push @listed, $line;
}
close $fh or croak "MANIFEST: $!";

my @found;
find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if -d $_;
            my $rel = File::Spec->abs2rel( $_, $root );
            return if $rel =~ m{\A(?:blib|pm_to_blib|Makefile\z|MYMETA|Makefile[.]old)}xms;
            push @found, $rel;
        },
    },
    $root
);

is( [ sort @found ], [ sort @listed ], 'every file of perl/ is in MANIFEST and the reverse' );

for my $f (@listed) {
    ok( -e File::Spec->catfile( $root, $f ), "MANIFEST line exists: $f" );
}

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cf, '<', $cargo or croak "Cargo.toml: $!";
my $version;
while ( my $line = <$cf> ) {
    if ( $line =~ m{\Aversion\s*=\s*"([^"]+)"}xms ) { $version = $1; last }
}
close $cf or croak "Cargo.toml: $!";

use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
ok( lives { require Math::RiceMath::MaterialsOptical; }, 'load MaterialsOptical' );
is( $Math::RiceMath::MaterialsOptical::VERSION, $version, 'VERSION equals Cargo.toml version' );

done_testing;

1;
