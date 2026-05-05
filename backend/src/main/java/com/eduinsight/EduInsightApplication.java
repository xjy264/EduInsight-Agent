package com.eduinsight;

import org.mybatis.spring.annotation.MapperScan;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;

@MapperScan("com.eduinsight.mapper")
@SpringBootApplication
public class EduInsightApplication {

    public static void main(String[] args) {
        SpringApplication.run(EduInsightApplication.class, args);
    }
}
