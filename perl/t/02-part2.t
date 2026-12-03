package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use FindBin;
use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );

use Math::RiceMath::MaterialsOptical;

# The expected bits are rows of the results file that the gate writes from one run of the
# Rust functions on the generated fixture rows (tools/oracle); no value is typed here.
my $results = $ENV{RICEMATH_MATERIALS_OPTICAL_RESULTS}
    || File::Spec->catfile( $FindBin::Bin, ( File::Spec->updir ) x 2,
    'target', 'perl', 'fixture_results.tsv' );
plan skip_all => "no results file: $results" if !-e $results;

my @NAMES = qw(brendel_bormann cauchy conrady herzberger cauchy_derivatives
    conrady_derivatives herzberger_derivatives group_index group_velocity_dispersion
    dispersion_parameter abbe_number gas retro exotic gas_derivatives retro_derivatives
    exotic_derivatives parse_formula parse_tabulated);
my %MODULE = (
    brendel_bormann => [0],
    cauchy          => [ 1 .. 6 ],
    derived         => [ 7 .. 10 ],
    forms           => [ 11 .. 16 ],
    loader          => [ 17, 18 ]
);
my %SHAPE = (
    brendel_bormann        => [ 4, 'array' ],
    cauchy                 => [ 2, 'array' ],
    herzberger             => [ 1, 'array' ],
    cauchy_derivatives     => [ 2, 'array' ],
    herzberger_derivatives => [ 1, 'array' ],
    gas                    => [ 2, 'array' ],
    retro                  => [ 1, 'array' ],
    exotic                 => [ 1, 'array' ],
    gas_derivatives        => [ 2, 'array' ],
    retro_derivatives      => [ 1, 'array' ],
    exotic_derivatives     => [ 1, 'array' ],
    parse_formula          => [ 0, 'text' ],
    parse_tabulated        => [ 0, 'cap' ],
);
my $CLASS       = 'Math::RiceMath::MaterialsOptical::Error';
my %ERROR_CLASS = ( 1 => "${CLASS}::InvalidInput", 2 => "${CLASS}::NoValue" );

open my $fh, '<', $results or croak "$results: $!";
my %rows;
while ( my $line = <$fh> ) {
    chomp $line;
    my ( $tag, $bits, $fn, undef, $args, $values, $status, $field ) = split /\t/smx, $line;
    next if $tag ne 'R' || $fn > 18;
    push @{ $rows{$fn}{$bits} },
        { args => $args, values => $values, status => $status, field => $field };
}
close $fh or croak "$results: $!";

sub _doubles {
    my ($hex) = @_;
    return $hex eq q{-} ? () : map { unpack 'd>', pack 'H16', $_ } split /,/smx, $hex;
}

sub _bits {
    my (@values) = @_;
    return join q{,}, map { unpack 'H16', pack 'd>', $_ } @values;
}

sub _perl_args {
    my ( $name, @a )    = @_;
    my ( $n,    $tail ) = @{ $SHAPE{$name} || [ scalar @a, 'none' ] };
    my @head = splice @a, 0, $n;
    return ( @head,                        [@a] )  if $tail eq 'array';
    return ( pack 'C*',                    @a )    if $tail eq 'text';
    return ( pack( 'C*', @a[ 1 .. $#a ] ), $a[0] ) if $tail eq 'cap';
    return @head;
}

sub _flat {
    my ( $name, $r ) = @_;
    return @{$r}                  if ref $r eq 'ARRAY' && $name ne 'parse_tabulated';
    return ( $r->{re}, $r->{im} ) if ref $r eq 'HASH'  && exists $r->{re};
    return (
        $r->{formula},
        @{ $r->{range_um} },
        @{ $r->{coefficients} },
        $r->{count}, unpack 'C*', $r->{references}
    ) if ref $r eq 'HASH';
    return ( scalar @{$r}, map { @{$_} } @{$r} ) if ref $r eq 'ARRAY';
    return ($r);
}

sub _check_values {
    for my $fn ( 0 .. $#NAMES ) {
        my $name = $NAMES[$fn];
        for my $width ( 64, 32 ) {
            my $sub          = $width == 32 ? "${name}_f32" : $name;
            my $source_width = $fn >= 17    ? 'f64'         : "f$width";
            my @good         = grep { $_->{status} == 0 } @{ $rows{$fn}{$source_width} || [] };
            ok( @good >= 2, "$sub: two valid rows in the results" );
            my $call = Math::RiceMath::MaterialsOptical->can($sub);
            for my $row ( @good[ 0 .. 1 ] ) {
                my @got = _flat( $name, $call->( _perl_args( $name, _doubles( $row->{args} ) ) ) );
                my $expected = $row->{values};

               # Exact loader rows have f64 values; pack f rounds their numeric fields for the twin.
                if ( $width == 32 && $fn >= 17 ) {
                    $expected = _bits( map { unpack 'f', pack 'f', $_ } _doubles($expected) );
                }
                is( _bits(@got), $expected, "$sub: the bits of the Rust core" );
            }
        }
    }

    return;
}

_check_values();

for my $module ( sort keys %MODULE ) {
    my ($row) = grep { $_->{status} != 0 } map { @{ $rows{$_}{f64} || [] } } @{ $MODULE{$module} };
    my ($fn)  = grep {
        $rows{$_}{f64} && grep { $_ == $row }
            @{ $rows{$_}{f64} }
    } @{ $MODULE{$module} };
    my $name = $NAMES[$fn];
    my $call = Math::RiceMath::MaterialsOptical->can($name);
    my $err  = dies { $call->( _perl_args( $name, _doubles( $row->{args} ) ) ) };
    my $kind = $row->{status} & 255;
    isa_ok( $err, [ $ERROR_CLASS{$kind} ], "$module: $name throws the class of kind $kind" );
    is( $err->status, $row->{status}, "$module: status of the C detail" );
    is( $err->kind,   $kind,          "$module: kind" );
    is( $err->field,  $row->{field},  "$module: field of the C detail" ) if $kind == 1;
    like( "$err", qr/\w/smx, "$module: stringifies to the message" );
}

my $missing = dies {
    local $ENV{RICEMATH_MATERIALS_OPTICAL_LIB} = '/nonexistent/lib.so';
    Math::RiceMath::MaterialsOptical::FFI::library_path();
};
isa_ok( $missing, ["${CLASS}::LibraryNotFound"], 'a missing library' );
like( "$missing", qr/RICEMATH_MATERIALS_OPTICAL_LIB.*target/smx, 'the message names both places' );

my $pm = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, 'lib', 'Math', 'RiceMath',
    'MaterialsOptical.pm' );
open my $pf, '<', $pm or croak "$pm: $!";
my $source = do { local $/ = undef; <$pf> };
close $pf or croak "$pm: $!";
for my $export (@Math::RiceMath::MaterialsOptical::EXPORT_OK) {
    like( $source, qr/^=item[ ]\Q$export\E\(/smx, "POD for $export" );
}

done_testing;

1;
