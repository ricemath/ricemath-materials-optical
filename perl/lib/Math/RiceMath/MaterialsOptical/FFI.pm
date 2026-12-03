package Math::RiceMath::MaterialsOptical::FFI;

use strict;
use warnings;

use File::Basename qw(dirname);
use File::Spec;
use Exporter 'import';
use Math::RiceMath::MaterialsOptical::Error;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(ffi library_path record_type throw_detail);

my $ERR  = 'Math::RiceMath::MaterialsOptical::Error';
my $BASE = 'Math::RiceMath::MaterialsOptical::FFI';
my %SET  = (
    1  => 'expected',
    2  => 'found',
    4  => 'index',
    8  => 'expected_value',
    16 => 'found_value'
);
my @RECORDS = qw(Detail Complex Complex_f32 Formula Formula_f32);

# FFI::Platypus loads when the first function is made, so that the files compile without it.
## no critic (Modules::ProhibitMultiplePackages) -- the records are the C structs of the header
{

    package Math::RiceMath::MaterialsOptical::FFI::Detail;

    sub layout {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1(
            sint32        => 'code',
            uint32        => 'set',
            uint64        => 'expected',
            uint64        => 'found',
            uint64        => 'index',
            double        => 'expected_value',
            double        => 'found_value',
            'string(32)'  => 'field',
            'string(128)' => 'reason',
        );
    }
}
{

    package Math::RiceMath::MaterialsOptical::FFI::Complex;

    sub layout {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( double => 're', double => 'im' );
    }
}
{

    package Math::RiceMath::MaterialsOptical::FFI::Complex_f32;

    sub layout {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1( float => 're', float => 'im' );
    }
}
{

    package Math::RiceMath::MaterialsOptical::FFI::Formula;

    sub layout {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1(
            uint8        => 'formula',
            'double[2]'  => 'range_um',
            'double[17]' => 'coefficients',
            size_t       => 'count',
            opaque       => 'references',
            size_t       => 'references_len',
        );
    }
}
{

    package Math::RiceMath::MaterialsOptical::FFI::Formula_f32;

    sub layout {
        require FFI::Platypus::Record;
        return FFI::Platypus::Record::record_layout_1(
            uint8       => 'formula',
            'float[2]'  => 'range_um',
            'float[17]' => 'coefficients',
            size_t      => 'count',
            opaque      => 'references',
            size_t      => 'references_len',
        );
    }
}

my $FFI;

sub record_type {
    my ($name) = @_;

    # Every record argument in this binding is a pointer in the C header.
    return "record(${BASE}::$name)*";
}

sub library_path {
    my $file  = 'libricemath_materials_optical_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' );
    my $root  = File::Spec->catdir( dirname(__FILE__), ( File::Spec->updir ) x 5 );
    my $built = File::Spec->catfile( $root, 'target', 'release', $file );
    my $env   = $ENV{RICEMATH_MATERIALS_OPTICAL_LIB};
    return $env if defined $env && length $env && -e $env;
    return $built if !defined $env && -e $built;
    my $var   = 'RICEMATH_MATERIALS_OPTICAL_LIB' . ( defined $env ? "=$env (missing)" : q{} );
    my $class = "${ERR}::LibraryNotFound";
    return $class->throw(
        kind_name => 'library_not_found',
        reason    => "library not found: $var, or $built",
    );
}

sub ffi {
    return $FFI if $FFI;
    require FFI::Platypus;
    my @classes = map {"${BASE}::$_"} @RECORDS;
    $_->layout for @classes;
    my $new = FFI::Platypus->new( api => 2, lib => library_path() );
    $new->type( record_type($_) ) for @RECORDS;
    $FFI = $new;
    return $FFI;
}

sub throw_detail {
    my ( $code, $detail ) = @_;
    my %args = (
        status => $code,
        reason => _text( $detail->reason ),
        field  => _text( $detail->field ),
    );
    my $namer = ffi()->function( rm_materialsoptical_error_kind_name => ['sint32'] => 'string' );
    $args{kind_name} = $namer->call($code);
    my $presence = $detail->set;
    for my $bit ( sort { $a <=> $b } keys %SET ) {
        my $name = $SET{$bit};
        $args{$name} = $detail->$name if $presence & $bit;
    }
    return $ERR->throw_status(%args);
}

sub _text {
    my ($text) = @_;
    $text //= q{};
    $text =~ s/\0.*//smx;
    return $text;
}

1;

__END__

=head1 NAME

Math::RiceMath::MaterialsOptical::FFI - internal FFI::Platypus plumbing

=head1 DESCRIPTION

Internal. Finds the shared library (the path in C<RICEMATH_MATERIALS_OPTICAL_LIB>,
else C<target/release> under the repository root), makes the Platypus object and
the records of the C structs, and turns a non-zero code into an error object.

=cut
