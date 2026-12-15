package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Find;
use File::Spec;
use File::Temp qw(tempfile);
use FindBin;
use Pod::Checker;
use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
use Math::RiceMath::MaterialsOptical;

# Bound the standalone documentation check to less than one minute.
local $SIG{ALRM} = sub { croak 'POD check exceeded 50 seconds' };
alarm 50;
my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $lib  = File::Spec->catdir( $root,         'lib' );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "$path: $!";
    return $text;
}

# Given all library modules, when checked, then POD has no errors or warnings.
my @modules;
find(
    {   no_chdir => 1,
        wanted   => sub { push @modules, $File::Find::name if -f $_ && /[.]pm\z/smx; },
    },
    $lib
);
ok( @modules > 0, 'library modules found' );
for my $module ( sort @modules ) {
    my $diagnostics = q{};
    open my $sink, '>', \$diagnostics or croak "POD diagnostics: $!";
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $module, $sink );
    close $sink or croak "POD diagnostics: $!";
    is( $checker->num_errors,   0, "$module: zero POD errors" )   or diag $diagnostics;
    is( $checker->num_warnings, 0, "$module: zero POD warnings" ) or diag $diagnostics;
}
my $source = read_text( File::Spec->catfile( $lib, 'Math', 'RiceMath', 'MaterialsOptical.pm' ) );
my ($pod) = $source =~ m{^__END__\n(.*)\z}smx;
ok( defined $pod, 'POD follows module code' );
$pod //= q{};

# Given the main POD, when read, then CPAN sections and export notes are complete.
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE'
);
my @headings = $pod =~ m{^=head1[ ]([^\n]+)$}smxg;
is( \@headings, \@required, 'all 13 standard sections in order' );
like( $pod, qr{https://justanyone[.]com}smx, 'copyright site is present' );
my %sections = $pod =~ m{^=head2[ ](\w+)\n(.*?)(?=^=head[12][ ]|^=cut|\z)}smxg;
for my $name (@Math::RiceMath::MaterialsOptical::EXPORT_OK) {
    ok( defined $sections{$name} && $sections{$name} =~ /\S/smx, "$name has POD content" );
}
my ($synopsis) = $pod =~ m{^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1[ ])}smx;
$synopsis //= q{};
my @code = $synopsis =~ m{^[ \t]+([^\n]*\n)}smxg;
my $code = join q{}, @code;
like( $code, qr/use[ ]strict;/smx,                               'SYNOPSIS enables strict' );
like( $code, qr/use[ ]warnings;/smx,                             'SYNOPSIS enables warnings' );
like( $code, qr/use[ ]Math::RiceMath::MaterialsOptical[ ]qw/smx, 'SYNOPSIS imports functions' );
my @calls = grep { $code =~ /\b\Q$_\E\s*\(/smx } @Math::RiceMath::MaterialsOptical::EXPORT_OK;
ok( @calls >= 2 && @calls <= 3, 'SYNOPSIS calls two or three public functions' );
unlike( $code, qr/\$VERSION|::VERSION/smx, 'SYNOPSIS calculates results, not a version' );

# Given the extracted SYNOPSIS, when run, then it prints results and exits zero.
SKIP: {
    my $library  = eval { Math::RiceMath::MaterialsOptical::library_path() };
    my $error    = $@;
    my $explicit = grep { defined $_ && length $_ }
        @ENV{qw(RICEMATH_MATOPTICAL_LIB RICEMATH_MATERIALS_OPTICAL_LIB)};
    skip 'native library is absent on this machine', 3
        if !$explicit
        && ref $error
        && $error->isa('Math::RiceMath::MaterialsOptical::Error::LibraryNotFound');
    croak $error if $error;
    ok( defined $library && -f $library, 'native library exists for SYNOPSIS' );
    my ( $script, $path ) = tempfile( 'materials-optical-pod-XXXXXXXX', TMPDIR => 1, UNLINK => 1 );
    print {$script} $code or croak "write SYNOPSIS: $!";
    close $script         or croak "close SYNOPSIS: $!";
    open my $child, '-|', $^X, '-I' . $lib, $path or croak "run SYNOPSIS: $!";
    my $output = do { local $/ = undef; <$child> };
    ok( close($child), 'SYNOPSIS exits zero' );
    like( $output // q{}, qr/\S/smx, 'SYNOPSIS prints results' );
}

# Given Changes, when read, then it names the current distribution version.
my $changes = read_text( File::Spec->catfile( $root, 'Changes' ) );
my $version = $Math::RiceMath::MaterialsOptical::VERSION;
$version =~ s/\Av//smx;
like( $changes, qr/(?<![\d.])v?\Q$version\E(?![\d.])/smx, 'Changes names current version' );
alarm 0;
done_testing;
1;
