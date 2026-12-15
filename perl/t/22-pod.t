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

# Given all modules, when checked, then POD has no errors or warnings.
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_ || !/[.]pm\z/smx;
            my $checker = Pod::Checker->new( -warnings => 2 );
            $checker->parse_from_file($_);
            is( [ $checker->num_errors, $checker->num_warnings ], [ 0, 0 ], "$_: valid POD" );
        }
    },
    $lib
);
my $source   = read_text( File::Spec->catfile( $lib, 'Math', 'RiceMath', 'MaterialsOptical.pm' ) );
my ($pod)    = $source =~ m{^__END__\n(.*)\z}smx;
my @headings = $pod =~ m{^=head1[ ]([^\n]+)$}smxg;
is( \@headings,
    [   'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
        'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
        'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
        'COPYRIGHT AND LICENSE'
    ],
    '13 CPAN sections in order'
);
like( $pod, qr{https://justanyone[.]com}smx, 'copyright site' );
my %sections = $pod =~ m{^=head2[ ](\w+)\n(.*?)(?=^=head[12][ ]|^=cut|\z)}smxg;
for my $name (@Math::RiceMath::MaterialsOptical::EXPORT_OK) {
    ok( defined $sections{$name} && $sections{$name} =~ /\S/smx, "$name has POD content" );
}

# Given the SYNOPSIS, when run, then it prints results and exits zero.
my ($synopsis) = $pod =~ m{^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1[ ])}smx;
my $code       = join q{}, $synopsis =~ m{^[ \t]+([^\n]*\n)}smxg;
unlike( $code, qr/\$VERSION|::VERSION/smx, 'SYNOPSIS calculates results' );
SKIP: {
    my $library  = eval { Math::RiceMath::MaterialsOptical::library_path() };
    my $error    = $@;
    my $explicit = grep { defined $_ && length $_ }
        @ENV{qw(RICEMATH_MATOPTICAL_LIB RICEMATH_MATERIALS_OPTICAL_LIB)};
    skip 'native library is absent', 2
        if !$explicit
        && ref $error
        && $error->isa('Math::RiceMath::MaterialsOptical::Error::LibraryNotFound');
    croak $error if $error;
    my ( $script, $path ) = tempfile( TMPDIR => 1, UNLINK => 1 );
    print {$script} $code or croak "write SYNOPSIS: $!";
    close $script         or croak "close SYNOPSIS: $!";
    open my $child, '-|', $^X, '-I' . $lib, $path or croak "run SYNOPSIS: $!";
    my $output = do { local $/ = undef; <$child> };
    ok( close($child), 'SYNOPSIS exits zero' );
    like( $output // q{}, qr/\S/smx, 'SYNOPSIS prints results' );
}
my $version = $Math::RiceMath::MaterialsOptical::VERSION;
$version =~ s/\Av//smx;
like(
    read_text( File::Spec->catfile( $root, 'Changes' ) ),
    qr/(?<![\d.])v?\Q$version\E(?![\d.])/smx,
    'Changes names current version'
);
alarm 0;
done_testing;
1;
