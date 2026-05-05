package com.eduinsight.ai;

import lombok.Data;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.List;

@Data
public class ParsedQuestion {
    private String questionNo;
    private String questionText;
    private BigDecimal fullScore;
    private String questionType;
    private String mainKnowledgePoint;
    private List<String> secondaryKnowledgePoints = new ArrayList<>();
    private List<String> abilityDimensions = new ArrayList<>();
    private String difficulty;
    private BigDecimal confidence;
    private String reason;
}
