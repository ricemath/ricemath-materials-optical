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
    $line =~ s/\s.*\z//smx;
    next if $line eq q{} || $line eq 'META.yml' || $line eq 'META.json';
    next if index( $line, 'MYMETA.' ) == 0;
    push @listed, $line;
}
close $fh or croak "MANIFEST: $!";

my @found;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $_;
            my $rel = File::Spec->abs2rel( $_, $root );
            $rel =~ s{\\}{/}smxg;
            return if $rel =~ m{\A(?:blib|pm_to_blib|Makefile\z|MYMETA|Makefile[.]old)}xms;
            return if $rel eq 'META.yml' || $rel eq 'META.json';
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
my $version;
if ( -f $cargo ) {
    open my $cf, '<', $cargo or croak "Cargo.toml: $!";
    while ( my $line = <$cf> ) {
        if ( $line =~ m{\Aversion\s*=\s*"([^"]+)"}xms ) { $version = $1; last }
    }
    close $cf or croak "Cargo.toml: $!";
}

use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
ok( lives { require Math::RiceMath::MaterialsOptical; }, 'load MaterialsOptical' );
my $perl_version = $Math::RiceMath::MaterialsOptical::VERSION;
$perl_version =~ s/\Av//smx;
is( $perl_version, $version, 'VERSION equals Cargo.toml version' ) if defined $version;

# Repository-only checks: the CPAN workflow file is not in the tarball.
sub check_cpan_workflow {
    my ($path) = @_;
    open my $wf, '<', $path or croak "cpan.yml: $!";
    my $text = do { local $/ = undef; <$wf> };
    close $wf or croak "cpan.yml: $!";

    # Each pair: a plain string the workflow must contain, and the test name.
    # Given the CPAN workflow, when read, then it has every required line.
    my @required = (
        [ "on:\n",                   'cpan.yml has an on: block' ],
        [ "tags: ['v*', 'perl-v*']", 'cpan.yml triggers on v* and perl-v* tags' ],
        [ "workflow_dispatch:",      'cpan.yml triggers on workflow_dispatch' ],
        [   'cargo build --locked --release -p ricemath-materials-optical-capi',
            'cpan.yml builds the C library'
        ],
        [ 'RICEMATH_MATOPTICAL_LIB', 'cpan.yml sets RICEMATH_MATOPTICAL_LIB' ],
        [   'fastapi.metacpan.org/v1/release/Math-RiceMath-MaterialsOptical-',
            'cpan.yml checks MetaCPAN for duplicates'
        ],
        [ 'environment: cpan',                          'cpan.yml uses environment cpan' ],
        [ "github.event_name == 'push'",                'cpan.yml gates upload on push events' ],
        [ "startsWith(github.ref, 'refs/tags/v')",      'cpan.yml gates upload on v tags' ],
        [ "startsWith(github.ref, 'refs/tags/perl-v')", 'cpan.yml gates upload on perl-v tags' ],
        [   'cpan-upload -u "$PAUSE_USER" -p "$PAUSE_PASSWORD"',
            'cpan.yml uploads with cpan-upload'
        ],
    );
    for my $pair (@required) {
        my ( $needle, $name ) = @{$pair};
        ok( index( $text, $needle ) >= 0, $name );
    }
    return;
}

SKIP: {
    my $workflow
        = File::Spec->catfile( $root, File::Spec->updir, '.github', 'workflows', 'cpan.yml' );
    skip 'repository checkout required' if !-e $workflow;
    check_cpan_workflow($workflow);
}

done_testing;

1;
