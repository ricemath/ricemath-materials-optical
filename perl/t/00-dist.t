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
SKIP: {
    my $workflow = File::Spec->catfile( $root, File::Spec->updir, '.github', 'workflows', 'cpan.yml' );
    skip 'repository checkout required' if !-e $workflow;
    open my $wf, '<', $workflow or croak "cpan.yml: $!";
    my $text = do { local $/ = undef; <$wf> };
    close $wf or croak "cpan.yml: $!";
    # Given the CPAN workflow, when read, then it triggers on v*, perl-v* and workflow_dispatch.
    like( $text, qr/^on:/msx, 'cpan.yml has an on: block' );
    like( $text, qr/tags:\s*\[\s*'v\*',\s*'perl-v\*'\s*\]/msx, 'cpan.yml triggers on v* and perl-v* tags' );
    like( $text, qr/^\s*workflow_dispatch:/msx, 'cpan.yml triggers on workflow_dispatch' );
    # Given the CPAN workflow, when read, then it builds the C library and tests the unpacked tarball.
    like( $text, qr/cargo build --locked --release -p ricemath-materials-optical-capi/msx, 'cpan.yml builds the C library' );
    like( $text, qr/RICEMATH_MATOPTICAL_LIB/msx, 'cpan.yml sets RICEMATH_MATOPTICAL_LIB' );
    # Given the CPAN workflow, when read, then it checks MetaCPAN for duplicates.
    like( $text, qr{fastapi\.metacpan\.org/v1/release/Math-RiceMath-MaterialsOptical-}msx, 'cpan.yml checks MetaCPAN for duplicates' );
    # Given the CPAN workflow, when read, then cpan-upload runs in environment cpan on tag pushes only.
    like( $text, qr/environment:\s*cpan\b/msx, 'cpan.yml uses environment cpan' );
    like( $text, qr/github\.event_name == 'push'/msx, 'cpan.yml gates upload on push events' );
    like( $text, qr{startsWith\(github\.ref, 'refs/tags/v'\)}msx, 'cpan.yml gates upload on v tags' );
    like( $text, qr{startsWith\(github\.ref, 'refs/tags/perl-v'\)}msx, 'cpan.yml gates upload on perl-v tags' );
    like( $text, qr/cpan-upload -u "\$PAUSE_USER" -p "\$PAUSE_PASSWORD"/msx, 'cpan.yml uploads with cpan-upload' );
    my ($upload_line) = $text =~ m{^(.*cpan-upload\s.*)$}msx;
    my ($job_text)    = $text =~ m{^  publish:\n(.*)\z}msx;
    ok( defined $job_text && $job_text =~ /cpan-upload/msx, 'cpan-upload is in the publish job only' );
    ok( defined $upload_line, 'cpan-upload command line exists' );
}

done_testing;

1;
