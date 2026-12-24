package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use FindBin;
use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
use Math::RiceMath::MaterialsOptical qw(conrady drude material refractive_index);

my $root      = File::Spec->catdir( $FindBin::Bin, ( File::Spec->updir ) x 2 );
my $reference = File::Spec->catfile( $root, 'tests', 'data', 'uncertain_reference.tsv' );
plan skip_all => 'repository checkout required' if !-e $reference;
my %PARTS = map { $_ => 1 }
    qw(conrady_derivatives nk_from_permittivity permittivity_from_nk drude tauc_lorentz);
my @OUT = ( [], ['value'], [ 're', 'im' ], [ 'n', 'dn', 'd2n' ] );

sub _rows {
    open my $fh, '<', $reference or croak "$reference: $!";
    my @lines = grep { !/\A(?:[#]|function\t)/smx } <$fh>;
    my @rows  = map  { [ split /\t/smx, s/\n\z//smxr ] } @lines;
    close $fh or croak "$reference: $!";
    return @rows;
}

sub _close {
    my ( $got, $want, $tol ) = @_;
    return abs( $got - $want ) <= $tol * abs($want) + 1e-13;
}

# Given the reference rows, when the measured calls run, then value, std_dev and gradient agree.
my $checked = 0;
for my $row ( _rows() ) {
    my ( $function, $index, $args, $sigma, $part, $value, $gradient, $sd, $tol ) = @{$row};
    next if $function !~ s/_u\z//smx;
    next if $function eq 'nk_from_permittivity';    # complex plain argument: no Perl record form
    my @v    = split /,/smx, $args;
    my @s    = split /,/smx, $sigma;
    my @in   = map { { value => $v[$_] + 0, std_dev => $s[$_] + 0 } } 0 .. $#v;
    my $call = Math::RiceMath::MaterialsOptical->can($function);
    my $got  = $function eq 'refractive_index' ? $call->( material($index), @in ) : $call->(@in);
    my $name = ( $function =~ /conrady_derivatives/smx ? [ 'n', 'dn', 'd2n' ] : [ 're', 'im' ] )
        ->[$part];
    $got = $got->{$name} if $PARTS{$function};
    ok( _close( $got->{value},   $value + 0, $tol ), "$function value" );
    ok( _close( $got->{std_dev}, $sd + 0,    $tol ), "$function std_dev" );
    my @grad = split /,/smx, $gradient;
    ok( _close( $got->{gradient}[$_], $grad[$_] + 0, $tol ), "$function gradient $_" )
        for 0 .. $#grad;
    $checked++;
}
ok( $checked > 10, 'reference rows were checked' );

# Given plain numbers, when mixed with exact records, then nominal bits equal the plain call.
my $plain = conrady( 0.8,                            1.5, 0.01, 0.001 );
my $exact = conrady( { value => 0.8, std_dev => 0 }, 1.5, 0.01, 0.001 );
is( unpack( 'H*', pack 'd', $exact->{value} ),
    unpack( 'H*', pack 'd', $plain ),
    'bits equal plain'
);
is( $exact->{std_dev},      0,       'exact inputs give zero variance' );
is( ref $exact->{gradient}, 'ARRAY', 'gradient is returned' );

# Given bad standard deviations, when called, then the error names std_dev.
for my $bad ( -1, 'inf', 'nan', 'x' ) {
    my $text
        = eval { conrady( { value => 0.8, std_dev => $bad }, 1.5, 0.01, 0.001 ); 1 } ? q{} : "$@";
    like( $text, qr/std_dev/smx, "std_dev $bad is refused" );
}
like( dies { conrady( { value => 0.8 }, 1.5, 0.01, 0.001 ) }, qr/std_dev/smx, 'missing std_dev' );

# Given an Uncertain object, when called, then the correlation loss is named.
like(
    dies { conrady( bless( {}, 'Math::RiceMath::Uncertain' ), 1.5, 0.01, 0.001 ) },
    qr/correlations\swould\sbe\slost/smx,
    'Uncertain object refused'
);

# Given a complex result, when called with records, then each part holds a measured value.
my $eps = drude( { value => 1, std_dev => 0.01 }, 2, 3, 0.1 );
is( [ sort keys %{$eps} ], [qw(im re unavailable warnings)], 'complex result keys' );
ok( defined $eps->{re}{std_dev}, 're std_dev' );
my $n = refractive_index( material(0), { value => 1, std_dev => 0.001 } );
ok( defined $n->{value}, 'refractive_index with a material record' );
done_testing;
1;
