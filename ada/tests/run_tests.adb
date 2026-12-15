with Ada.Command_Line;
with AUnit.Run;
with AUnit.Reporter.Text;
with Brendel_Bormann_Tests;

procedure Run_Tests is
   function Run is new
     AUnit.Run.Test_Runner_With_Status (Brendel_Bormann_Tests.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
