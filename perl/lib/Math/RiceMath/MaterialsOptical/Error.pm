package Math::RiceMath::MaterialsOptical::Error;
use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => \&message, fallback => 1;
our $VERSION = '0.1.0';
my @FIELDS = qw(status kind kind_name field reason position
    expected found index expected_value found_value);
my %CLASS_OF = ( 1 => 'InvalidInput', 2 => 'NoValue', 3 => 'NullPointer', 4 => 'Panic' );

sub new {
    my ( $class, %args ) = @_;
    return bless {%args}, $class;
}

sub throw {
    my ( $class, %args ) = @_;
    croak $class->new(%args);
}

sub throw_status {
    my ( $class, %args ) = @_;
    my $kind = $args{status} & 255;
    my $pos  = $args{status} >> 8;
    my $name = $CLASS_OF{$kind} || 'UnknownError';
    $args{kind}     = $kind;
    $args{position} = $pos ? $pos - 1 : undef;
    my $target = "${class}::${name}";
    return $target->throw(%args);
}

sub message {
    my ($self) = @_;
    my $text = $self->{kind_name} // 'error';
    $text .= " at argument $self->{position}" if defined $self->{position};
    $text .= " ($self->{field})"              if length( $self->{field}  // q{} );
    $text .= ": $self->{reason}"              if length( $self->{reason} // q{} );
    return $text;
}
for my $name (@FIELDS) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- accessors are made from one list
    no strict 'refs';
    *{$name} = sub { my ($self) = @_; return $self->{$name} };
}
for my $name ( values %CLASS_OF, 'UnknownError', 'LibraryNotFound' ) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- install the shared base class
    no strict 'refs';
    @{ __PACKAGE__ . "::${name}::ISA" } = (__PACKAGE__);
}
1;
__END__

=head1 NAME

Math::RiceMath::MaterialsOptical::Error - error classes of the optical materials functions

=head1 DESCRIPTION

Errors stringify to a message. Accessors: C<status>, C<kind>, C<kind_name>, C<field>,
C<reason>, C<position>, C<expected>, C<found>, C<index>, C<expected_value>, C<found_value>.
Numeric accessors return undef when their presence bit is clear.

=cut
