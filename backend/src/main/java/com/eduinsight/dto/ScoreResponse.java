package com.eduinsight.dto;

import lombok.Data;

import java.math.BigDecimal;

@Data
public class ScoreResponse {
    private Long id;
    private Long questionId;
    private String questionNo;
    private String questionText;
    private BigDecimal score;
    private BigDecimal fullScore;
}
