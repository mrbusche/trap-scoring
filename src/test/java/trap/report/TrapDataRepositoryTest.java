package trap.report;

import com.opencsv.CSVReader;
import com.opencsv.exceptions.CsvValidationException;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import trap.model.RoundScore;
import trap.model.TrapRoundScore;

import java.io.IOException;
import java.io.StringReader;
import java.nio.file.Files;
import java.nio.file.Path;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.Mockito.mockConstruction;
import static org.mockito.Mockito.when;

class TrapDataRepositoryTest {
    private final TrapDataRepository repository = new TrapDataRepository();

    @Test
    void readsAndMapsCsvFile(@TempDir Path tempDir) throws Exception {
        String type = tempDir.resolve("singles").toString();
        Files.writeString(Path.of(type + ".csv"), """
                Header
                0,123,Singles,10,Ankeny,2024,Squad,Team Club,Player,,Varsity,M,25,24,23,22,21,20,19,18
                """);

        RoundScore score = repository.readRoundScores(type).getFirst();

        assertEquals(123, score.eventId());
        assertEquals("Singles", score.event());
        assertEquals(10, score.locationId());
        assertEquals("Team Team", score.team());
        assertEquals("Player", score.athlete());
        assertEquals(25, score.round1());
        assertEquals(18, score.round8());
        assertEquals(type, score.type());
    }

    @Test
    void groupedLocationIdsCountAsDistinctLocationsInStandings() throws Exception {
        var csv = """
                Header
                0,"26,587",Event,"1,943",New Pioneer,2026,Squad,Albia,Ledger Smith,,Senior/Varsity,M,47,49
                0,26766,Event,"1,817",Walnut Ridge,2026,Squad,Albia,Ledger Smith,,Senior/Varsity,M,47,46
                0,26800,Event,36,Lake Miami,2026,Squad,Albia,Ledger Smith,,Senior/Varsity,M,43,48
                """;
        var scores = repository.parseCsv(new StringReader(csv), "doublesskeet");
        assertEquals(26587, scores.getFirst().eventId());
        assertEquals(1943, scores.get(0).locationId());
        assertEquals(1817, scores.get(1).locationId());
        assertEquals(36, scores.get(2).locationId());

        var rounds = scores.stream().map(TrapRoundScore::new).toList();
        var service = new TrapService();
        var roundTotals = service.calculatePlayerRoundTotals(rounds);
        var individualTotals = service.calculatePlayerIndividualTotal(rounds, roundTotals);
        var finalTotals = service.calculatePlayerFinalTotal(individualTotals);

        assertEquals(280, finalTotals.get(rounds.getFirst().uniqueName()).total());
    }

    @Test
    void returnsEmptyListForEmptyAndHeaderOnlyCsv() throws Exception {
        assertTrue(repository.parseCsv(new StringReader(""), "singles").isEmpty());
        assertTrue(repository.parseCsv(new StringReader("Header\n"), "singles").isEmpty());
    }

    @Test
    void fillsMissingColumnsWithEmptyValues() throws Exception {
        RoundScore score = repository.parseCsv(new StringReader("Header\n0,1,Event"), "singles").getFirst();

        assertEquals(1, score.eventId());
        assertEquals("Event", score.event());
        assertEquals("", score.location());
        assertEquals("", score.team());
        assertEquals(0, score.round1());
    }

    @Test
    void wrapsCsvExceptionsWithTypeContext() {
        var csvException = new CsvValidationException("malformed csv");
        try (var ignored = mockConstruction(CSVReader.class, (mock, context) ->
                when(mock.readNext()).thenThrow(csvException))) {
            IOException exception = assertThrows(IOException.class,
                    () -> repository.parseCsv(new StringReader("Header"), "singles"));

            assertEquals("Failed to parse CSV for singles", exception.getMessage());
            assertEquals(csvException, exception.getCause());
        }
    }
}
