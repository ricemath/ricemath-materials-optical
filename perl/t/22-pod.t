package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Find;
use FindBin;
use Pod::Checker;
use lib "$FindBin::Bin/../lib";
use Math::RiceMath::MaterialsOptical;
my $root = "$FindBin::Bin/..";

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "$path: $!";
    return $text;
}

sub check_pod {
    return if !-f $_ || !/[.]pm\z/smx;
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file($_);
    return is( [ $checker->num_errors, $checker->num_warnings ], [ 0, 0 ], "$_: valid POD" );
}
find( { no_chdir => 1, wanted => \&check_pod }, "$root/lib" );
my $source   = read_text("$root/lib/Math/RiceMath/MaterialsOptical.pm");
my ($pod)    = $source =~ m{^__END__\n(.*)\z}smx;
my @headings = $pod =~ m{^=head1[ ]([^\n]+)$}smxg;
my @required = split /[|]/smx,
    'NAME|VERSION|SYNOPSIS|DESCRIPTION|INSTALLATION|EXPORTS|FUNCTIONS|ERRORS|'
    . 'NUMBER TYPES AND ACCURACY|SEE ALSO|SUPPORT|AUTHOR|COPYRIGHT AND LICENSE';
is( \@headings, \@required, '13 CPAN sections in order' );
like( $pod, qr{https://justanyone[.]com}smx,    'copyright site' );
like( $pod, qr{^=head2[ ]\Q$_\E\n\s*[^=\s]}smx, "$_ has POD content" )
    for @Math::RiceMath::MaterialsOptical::EXPORT_OK;
my ($synopsis) = $pod =~ m{^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1[ ])}smx;
my $code       = join q{}, $synopsis =~ m{^[ \t]+([^\n]*\n)}smxg;
unlike( $code, qr/\$VERSION|::VERSION/smx, 'SYNOPSIS calculates results' );
SKIP: {
    my $error = dies { Math::RiceMath::MaterialsOptical::library_path() };
    skip 'native library is absent', 2
        if ref $error
        && $error->isa('Math::RiceMath::MaterialsOptical::Error::LibraryNotFound')
        && $error->reason =~ /RICEMATH_MATOPTICAL_LIB[ ]is[ ]unset/smx;
    croak $error if $error;
    open my $child, '-|', $^X, "-I$root/lib", '-e', $code or croak "run SYNOPSIS: $!";
    my $output = do { local $/ = undef; <$child> };
    ok( close($child), 'SYNOPSIS exits zero' );
    like( $output // q{}, qr/\S/smx, 'SYNOPSIS prints results' );
}
my $version = $Math::RiceMath::MaterialsOptical::VERSION;
$version =~ s/\Av//smx;
like( read_text("$root/Changes"), qr/(?<![\d.])v?\Q$version\E(?![\d.])/smx, 'Changes version' );
done_testing;
1;
