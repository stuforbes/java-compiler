public class AssignmentToUndeclaredVariable {
    public static void main(String[] args) {
        message = "never declared";
        System.out.println(message);
    }
}
